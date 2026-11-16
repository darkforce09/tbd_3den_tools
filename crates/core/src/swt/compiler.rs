//! Sweet Markers (`swt_markers_a3`) briefing & Squad/Vehicle ORBAT compiler
//! (`editor.export_swt`).

use crate::bridge::BridgeCoordinator;
use crate::swt::layout::{
    audit_swt_text_overlaps, deconflict_cards, rdp_simplify, sanitize_swt_text, SwtItem, SwtScale,
    DEFAULT_LINE_PITCH_M,
};
use serde_json::json;
use std::collections::HashMap;
use std::time::Duration;
use tbd_protocol::subsystems::editor::{
    ExportSwtRequest, ExportSwtResponse, OverlayComment, OverlayMarker, OverlayPolyline,
    SwtCardSpec, SwtOrbatEntry, SwtRouteSpec,
};
use tbd_protocol::{ErrorCode, ProtocolError};

/// Maximum marker count accepted by `swt_markers_a3`'s clipboard import handler.
pub const MAX_SWT_ITEMS: usize = 500;

/// Compiles routes, tactical cards, and ORBAT sidebars into a Sweet Markers clipboard array,
/// optionally copying directly into Arma 3 (`copyToClipboard`) and projecting onto `[TBD AI Overlay]`.
pub fn execute_export_swt(
    coordinator: &BridgeCoordinator,
    mut req: ExportSwtRequest,
) -> Result<ExportSwtResponse, ProtocolError> {
    let (colors, markers) = resolve_modset_swt_tables(coordinator, &req);

    if req.auto_orbat_from_3den && req.orbat.is_empty() && coordinator.is_eden_live() {
        if let Ok(val) = coordinator.call_sqf(
            "discover_orbat",
            json!({ "side_filter": req.side_filter }),
            Duration::from_secs(8),
        ) {
            if let Some(arr) = val.get("orbat") {
                req.orbat = serde_json::from_value(arr.clone()).unwrap_or_default();
            }
        }
    }

    // De-conflict map cards in 2D before building markers so labels never collide!
    deconflict_cards(&mut req.cards, 44.0, DEFAULT_LINE_PITCH_M);

    // Adaptively raise RDP epsilon if a massive multi-corridor briefing approaches 500 items.
    let mut eps = req.rdp_epsilon_m.max(4.0);
    let mut built = compile_once(&colors, &markers, &req, eps, false);
    for pass in 0..8 {
        if built.items.len() <= MAX_SWT_ITEMS {
            break;
        }
        eps *= 1.45;
        let compact_dashes = pass >= 3;
        built = compile_once(&colors, &markers, &req, eps, compact_dashes);
    }

    if built.items.len() > MAX_SWT_ITEMS {
        built.items.truncate(MAX_SWT_ITEMS);
    }

    let swt_string = format_swt_clipboard_array(&built.items);
    if swt_string.contains(';') {
        return Err(ProtocolError::new(
            ErrorCode::InternalError,
            "compiled SWT string violated semicolon invariant",
        ));
    }

    let overlaps = audit_swt_text_overlaps(&built.items, 44.0, 118.0);

    let mut copied = false;
    if req.copy_to_clipboard
        && coordinator.is_eden_live()
        && coordinator
            .call_sqf(
                "copy_clipboard",
                json!({ "text": swt_string }),
                Duration::from_secs(5),
            )
            .is_ok()
    {
        copied = true;
    }

    if req.draw_in_eden && coordinator.is_eden_live() {
        let _ = coordinator.call_sqf(
            "draw_overlay",
            json!({
                "clear_existing": true,
                "markers": built.eden_markers,
                "polylines": built.eden_polylines,
                "comments": built.eden_comments,
                "notification": format!("AI Bridge: Projected SWT Plan ({} items)", built.items.len())
            }),
            Duration::from_secs(8),
        );
    }

    Ok(ExportSwtResponse {
        swt_clipboard_string: swt_string,
        marker_count: built.items.len(),
        effective_rdp_epsilon_m: round1(eps),
        modset_color_count: colors.len(),
        modset_marker_count: markers.len(),
        copied_to_arma_clipboard: copied,
        remaining_overlaps: overlaps,
    })
}

struct CompiledPack {
    items: Vec<SwtItem>,
    eden_markers: Vec<OverlayMarker>,
    eden_polylines: Vec<OverlayPolyline>,
    eden_comments: Vec<OverlayComment>,
}

fn compile_once(
    colors: &[String],
    markers: &[String],
    req: &ExportSwtRequest,
    eps: f64,
    compact_dashes: bool,
) -> CompiledPack {
    let color_map: HashMap<String, usize> = colors
        .iter()
        .enumerate()
        .map(|(i, c)| (c.to_ascii_lowercase(), i))
        .collect();
    let marker_map: HashMap<String, i32> = markers
        .iter()
        .enumerate()
        .map(|(i, m)| (m.to_ascii_lowercase(), i as i32))
        .collect();

    let default_col = *color_map.get("colorblack").unwrap_or(&0);
    let default_mrk = *marker_map
        .get("hd_dot")
        .or_else(|| marker_map.get("mil_dot"))
        .unwrap_or(&0);

    let resolve_c = |name: &str| -> usize {
        *color_map
            .get(&name.to_ascii_lowercase())
            .unwrap_or(&default_col)
    };
    let resolve_m = |name: &str| -> i32 {
        *marker_map
            .get(&name.to_ascii_lowercase())
            .unwrap_or(&default_mrk)
    };

    let mut pack = CompiledPack {
        items: Vec::new(),
        eden_markers: Vec::new(),
        eden_polylines: Vec::new(),
        eden_comments: Vec::new(),
    };

    // 1. Routes & Phase Lines.
    for route in &req.routes {
        emit_route(
            &mut pack,
            route,
            eps,
            compact_dashes,
            &resolve_c,
            &resolve_m,
        );
    }

    // 2. Stacked Tactical Cards & Pointer Lines.
    for card in &req.cards {
        emit_card(&mut pack, card, &resolve_c, &resolve_m);
    }

    // 3. Framed ORBAT Margin Sidebar.
    if !req.orbat.is_empty() {
        let top_left = req
            .sidebar_top_left_xy
            .unwrap_or_else(|| auto_sidebar_origin(req));
        emit_orbat_sidebar(
            &mut pack, &req.title, &req.orbat, top_left, &resolve_c, &resolve_m,
        );
    }

    pack
}

fn emit_route(
    pack: &mut CompiledPack,
    route: &SwtRouteSpec,
    eps: f64,
    compact_dashes: bool,
    resolve_c: &impl Fn(&str) -> usize,
    resolve_m: &impl Fn(&str) -> i32,
) {
    let simp = rdp_simplify(&route.points, eps);
    if simp.len() < 2 {
        return;
    }

    pack.eden_polylines.push(OverlayPolyline {
        points: simp.iter().map(|p| [round1(p[0]), round1(p[1])]).collect(),
        color: route.color.clone(),
        alpha: 0.92,
    });

    let total_len: f64 = simp
        .windows(2)
        .map(|w| (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1]))
        .sum();
    let mid_d = total_len * 0.5;
    let mut acc = 0.0_f64;
    let mut labeled = false;
    let col_idx = resolve_c(&route.color);

    for (i, seg) in simp.windows(2).enumerate() {
        let (x0, y0) = (seg[0][0], seg[0][1]);
        let (x1, y1) = (seg[1][0], seg[1][1]);
        let seg_len = (x1 - x0).hypot(y1 - y0);
        if seg_len < 3.0 {
            continue;
        }

        if route.dashed && !compact_dashes {
            let step = 260.0;
            let dash = 135.0;
            let n_d = ((seg_len / step).floor() as usize).max(1);
            let ux = (x1 - x0) / seg_len;
            let uy = (y1 - y0) / seg_len;
            for k in 0..n_d {
                let s0 = (k as f64) * step;
                let s1 = (s0 + dash).min(seg_len);
                if s1 - s0 >= 25.0 {
                    add_line_seg(
                        &mut pack.items,
                        x0 + ux * s0,
                        y0 + uy * s0,
                        x0 + ux * s1,
                        y0 + uy * s1,
                        col_idx,
                        route.half_width_m,
                    );
                }
            }
        } else {
            add_line_seg(&mut pack.items, x0, y0, x1, y1, col_idx, route.half_width_m);
        }

        if !labeled
            && (!route.label.is_empty() || route.dashed)
            && (acc + seg_len >= mid_d || i + 2 == simp.len())
        {
            let t_seg = ((mid_d - acc) / seg_len.max(1.0)).clamp(0.1, 0.9);
            let mx = x0 + t_seg * (x1 - x0);
            let my = y0 + t_seg * (y1 - y0);
            let hdg = compass_dir(x0, y0, x1, y1);
            let clean = sanitize_swt_text(&route.label);
            pack.items.push(SwtItem {
                text: clean.clone(),
                pos_xy: [round1(mx), round1(my)],
                marker_idx: resolve_m("mil_arrow2"),
                color_idx: col_idx,
                dir_deg: round1(hdg),
                scale: SwtScale::Icon(0.72),
            });
            pack.eden_markers.push(OverlayMarker {
                x: round1(mx),
                y: round1(my),
                shape: "ICON".into(),
                marker_type: "mil_arrow2".into(),
                color: route.color.clone(),
                brush: "SolidBorder".into(),
                text: clean,
                a: 0.72,
                b: 0.72,
                angle_deg: round1(hdg),
                alpha: 0.9,
            });
            labeled = true;
        }
        acc += seg_len;
    }
}

fn emit_card(
    pack: &mut CompiledPack,
    card: &SwtCardSpec,
    resolve_c: &impl Fn(&str) -> usize,
    resolve_m: &impl Fn(&str) -> i32,
) {
    let cx = card.card_xy[0];
    let cy_top = card.card_xy[1];

    if let Some([ax, ay]) = card.anchor_xy {
        let a_col_name = card
            .anchor_color
            .clone()
            .or_else(|| card.lines.first().map(|l| l.color.clone()))
            .unwrap_or_else(|| "ColorYellow".to_string());
        let a_col_idx = resolve_c(&a_col_name);

        if let Some(ref ic) = card.anchor_icon {
            pack.items.push(SwtItem {
                text: String::new(),
                pos_xy: [round1(ax), round1(ay)],
                marker_idx: resolve_m(ic),
                color_idx: a_col_idx,
                dir_deg: 0.0,
                scale: SwtScale::Icon(0.85),
            });
            pack.eden_markers.push(OverlayMarker {
                x: round1(ax),
                y: round1(ay),
                shape: "ICON".into(),
                marker_type: ic.clone(),
                color: a_col_name.clone(),
                brush: "SolidBorder".into(),
                text: String::new(),
                a: 0.85,
                b: 0.85,
                angle_deg: 0.0,
                alpha: 0.9,
            });
        }

        let cy_bot = cy_top - (card.lines.len().saturating_sub(1) as f64) * DEFAULT_LINE_PITCH_M;
        let attach_y = if ay > cy_top {
            cy_top
        } else if ay < cy_bot {
            cy_bot
        } else {
            0.5 * (cy_top + cy_bot)
        };
        if (ax - cx).hypot(ay - attach_y) > 180.0 {
            add_line_seg(&mut pack.items, cx - 25.0, attach_y, ax, ay, a_col_idx, 2.8);
        }
    }

    for (idx, line) in card.lines.iter().enumerate() {
        let ly = cy_top - (idx as f64) * DEFAULT_LINE_PITCH_M;
        let clean = sanitize_swt_text(&line.text);
        let sc = line.scale.clamp(0.25, 2.0);
        pack.items.push(SwtItem {
            text: clean.clone(),
            pos_xy: [round1(cx), round1(ly)],
            marker_idx: resolve_m(&line.icon),
            color_idx: resolve_c(&line.color),
            dir_deg: 0.0,
            scale: SwtScale::Icon(round2(sc)),
        });
        pack.eden_markers.push(OverlayMarker {
            x: round1(cx),
            y: round1(ly),
            shape: "ICON".into(),
            marker_type: line.icon.clone(),
            color: line.color.clone(),
            brush: "SolidBorder".into(),
            text: clean.clone(),
            a: round2(sc),
            b: round2(sc),
            angle_deg: 0.0,
            alpha: 0.9,
        });
        if idx == 0 && !clean.is_empty() {
            pack.eden_comments.push(OverlayComment {
                x: round1(cx),
                y: round1(ly),
                z_agl_m: 12.0,
                text: clean,
            });
        }
    }
}

fn emit_orbat_sidebar(
    pack: &mut CompiledPack,
    title: &str,
    orbat: &[SwtOrbatEntry],
    top_left: [f64; 2],
    resolve_c: &impl Fn(&str) -> usize,
    resolve_m: &impl Fn(&str) -> i32,
) {
    let sx = top_left[0];
    let mut cur_y = top_left[1];
    let border_col = orbat
        .first()
        .map(|e| resolve_c(&e.color))
        .unwrap_or_else(|| resolve_c("ColorWEST"));

    // Top border rule.
    add_line_seg(
        &mut pack.items,
        sx - 60.0,
        cur_y + 90.0,
        sx + 2150.0,
        cur_y + 90.0,
        border_col,
        9.0,
    );

    let header_txt = if title.trim().is_empty() {
        format!("TACTICAL ORBAT & VEHICLE PLAN ({} PACKAGES)", orbat.len())
    } else {
        sanitize_swt_text(title)
    };
    pack.items.push(SwtItem {
        text: header_txt,
        pos_xy: [round1(sx), round1(cur_y)],
        marker_idx: resolve_m("b_hq"),
        color_idx: border_col,
        dir_deg: 0.0,
        scale: SwtScale::Icon(0.9),
    });
    cur_y -= DEFAULT_LINE_PITCH_M + 30.0;

    for (idx, entry) in orbat.iter().enumerate() {
        let col_idx = resolve_c(&entry.color);
        let grp_str = if entry.groups.is_empty() {
            String::new()
        } else {
            format!(": {}", entry.groups.join(" + "))
        };
        let line1 = sanitize_swt_text(&format!(
            "[{}] {}{} ({}u)",
            idx + 1,
            entry.package_name,
            grp_str,
            entry.unit_count
        ));
        pack.items.push(SwtItem {
            text: line1,
            pos_xy: [round1(sx), round1(cur_y)],
            marker_idx: resolve_m(&entry.icon),
            color_idx: col_idx,
            dir_deg: 0.0,
            scale: SwtScale::Icon(0.78),
        });
        cur_y -= DEFAULT_LINE_PITCH_M;

        if !entry.vehicle_assignment.is_empty() || !entry.task_summary.is_empty() {
            let line2 = sanitize_swt_text(&format!(
                "  {} -> {}",
                entry.vehicle_assignment, entry.task_summary
            ));
            pack.items.push(SwtItem {
                text: line2,
                pos_xy: [round1(sx), round1(cur_y)],
                marker_idx: resolve_m("hd_dot"),
                color_idx: col_idx,
                dir_deg: 0.0,
                scale: SwtScale::Icon(0.35),
            });
            cur_y -= DEFAULT_LINE_PITCH_M;
        }
        cur_y -= 20.0;
    }

    // Bottom & left frame border rules.
    add_line_seg(
        &mut pack.items,
        sx - 60.0,
        cur_y + 50.0,
        sx + 2150.0,
        cur_y + 50.0,
        border_col,
        8.0,
    );
    add_line_seg(
        &mut pack.items,
        sx - 60.0,
        top_left[1] + 90.0,
        sx - 60.0,
        cur_y + 50.0,
        border_col,
        8.0,
    );
}

fn auto_sidebar_origin(req: &ExportSwtRequest) -> [f64; 2] {
    let mut max_x = 4000.0_f64;
    let mut max_y = 6000.0_f64;
    for r in &req.routes {
        for &[x, y] in &r.points {
            max_x = max_x.max(x);
            max_y = max_y.max(y);
        }
    }
    for c in &req.cards {
        max_x = max_x.max(c.card_xy[0] + 1400.0);
        max_y = max_y.max(c.card_xy[1]);
    }
    [max_x + 450.0, max_y + 200.0]
}

fn add_line_seg(
    items: &mut Vec<SwtItem>,
    x0: f64,
    y0: f64,
    x1: f64,
    y1: f64,
    color_idx: usize,
    half_w_m: f64,
) {
    let dist = (x1 - x0).hypot(y1 - y0);
    if dist < 2.0 {
        return;
    }
    let mx = 0.5 * (x0 + x1);
    let my = 0.5 * (y0 + y1);
    let hdg = compass_dir(x0, y0, x1, y1);
    items.push(SwtItem {
        text: String::new(),
        pos_xy: [round1(mx), round1(my)],
        marker_idx: -2,
        color_idx,
        dir_deg: round1(hdg),
        scale: SwtScale::Rect([round1(half_w_m), round1(0.5 * dist)]),
    });
}

/// Formats compiled [`SwtItem`] entries into the exact `[item0,item1,...]` clipboard string
/// expected by `swt_markers_a3`.
pub fn format_swt_clipboard_array(items: &[SwtItem]) -> String {
    let mut parts = Vec::with_capacity(items.len());
    for item in items {
        let esc = sanitize_swt_text(&item.text).replace('"', "\"\"");
        let scale_str = match item.scale {
            SwtScale::Icon(s) => fmt_num(s),
            SwtScale::Rect([w, l]) => format!("[{},{}]", fmt_num(w), fmt_num(l)),
        };
        parts.push(format!(
            "[\"{esc}\",[{},{}],{},{},{},{scale_str}]",
            fmt_num(item.pos_xy[0]),
            fmt_num(item.pos_xy[1]),
            item.marker_idx,
            item.color_idx,
            fmt_num(item.dir_deg),
        ));
    }
    format!("[{}]", parts.join(","))
}

fn resolve_modset_swt_tables(
    coordinator: &BridgeCoordinator,
    req: &ExportSwtRequest,
) -> (Vec<String>, Vec<String>) {
    if !req.marker_colors_override.is_empty() && !req.marker_types_override.is_empty() {
        return (
            req.marker_colors_override.clone(),
            req.marker_types_override.clone(),
        );
    }
    if let Some(cached) = coordinator.get_cached_swt_tables() {
        return cached;
    }
    if coordinator.is_eden_live() {
        if let Ok(val) = coordinator.call_sqf("swt_tables", json!({}), Duration::from_secs(6)) {
            let cols: Vec<String> = val
                .get("colors")
                .and_then(|v| serde_json::from_value(v.clone()).ok())
                .unwrap_or_default();
            let mrks: Vec<String> = val
                .get("markers")
                .and_then(|v| serde_json::from_value(v.clone()).ok())
                .unwrap_or_default();
            if !cols.is_empty() && !mrks.is_empty() {
                coordinator.cache_swt_tables(cols.clone(), mrks.clone());
                return (cols, mrks);
            }
        }
    }
    default_vanilla_swt_tables()
}

fn default_vanilla_swt_tables() -> (Vec<String>, Vec<String>) {
    let colors = [
        "Default",
        "ColorBlack",
        "ColorGrey",
        "ColorRed",
        "ColorBrown",
        "ColorOrange",
        "ColorYellow",
        "ColorKhaki",
        "ColorGreen",
        "ColorBlue",
        "ColorPink",
        "ColorWhite",
        "ColorWEST",
        "ColorEAST",
        "ColorGUER",
        "ColorCIV",
        "ColorUNKNOWN",
    ]
    .into_iter()
    .map(String::from)
    .collect();

    let markers = [
        "hd_dot",
        "hd_objective",
        "hd_flag",
        "hd_arrow",
        "hd_ambush",
        "hd_destroy",
        "hd_start",
        "hd_end",
        "hd_pickup",
        "hd_join",
        "hd_warning",
        "hd_unknown",
        "mil_dot",
        "mil_objective",
        "mil_flag",
        "mil_arrow",
        "mil_arrow2",
        "mil_ambush",
        "mil_destroy",
        "mil_start",
        "mil_end",
        "mil_pickup",
        "mil_join",
        "mil_warning",
        "mil_triangle",
        "mil_box",
        "mil_circle",
        "b_hq",
        "b_inf",
        "b_motor_inf",
        "b_mech_inf",
        "b_armor",
        "b_recon",
        "b_air",
        "b_plane",
        "b_uav",
        "o_hq",
        "o_inf",
        "o_motor_inf",
        "o_mech_inf",
        "o_armor",
        "o_recon",
        "o_air",
        "o_plane",
        "o_uav",
        "n_hq",
        "n_inf",
        "n_motor_inf",
        "n_mech_inf",
        "n_armor",
        "n_recon",
        "n_air",
    ]
    .into_iter()
    .map(String::from)
    .collect();

    (colors, markers)
}

fn compass_dir(x0: f64, y0: f64, x1: f64, y1: f64) -> f64 {
    (x1 - x0).atan2(y1 - y0).to_degrees().rem_euclid(360.0)
}

fn fmt_num(v: f64) -> String {
    let r = (v * 100.0).round() / 100.0;
    if (r - r.round()).abs() < 1e-6 {
        format!("{}", r.round() as i64)
    } else {
        format!("{r}")
    }
}

#[inline]
fn round1(v: f64) -> f64 {
    (v * 10.0).round() / 10.0
}

#[inline]
fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::callback::CallbackBridge;
    use tbd_protocol::subsystems::editor::SwtCardLine;

    #[test]
    fn sanitizes_semicolons_deconflicts_overlaps_and_caps_at_500() {
        let coord = BridgeCoordinator::new(CallbackBridge::new());
        let mut dense_routes = Vec::new();
        for r_idx in 0..12 {
            let mut pts = Vec::new();
            for k in 0..80 {
                let x = 1000.0 + (k as f64) * 45.0;
                let y = 2000.0 + (r_idx as f64) * 180.0 + ((k as f64) * 0.7).sin() * 65.0;
                pts.push([x, y]);
            }
            dense_routes.push(SwtRouteSpec {
                points: pts,
                color: "ColorWEST".into(),
                half_width_m: 8.0,
                dashed: true,
                label: format!("Route #{r_idx}; Fast\"Quote"),
            });
        }

        // Place two cards on the exact same [x, y] to verify automatic 2D AABB de-confliction!
        let cards = vec![
            SwtCardSpec {
                card_xy: [2200.0, 4500.0],
                anchor_xy: Some([2800.0, 4550.0]),
                anchor_icon: Some("mil_objective".into()),
                anchor_color: Some("ColorWEST".into()),
                lines: vec![
                    SwtCardLine {
                        icon: "b_motor_inf".into(),
                        color: "ColorWEST".into(),
                        text: "Alpha Card; Semicolon Test".into(),
                        scale: 0.85,
                    },
                    SwtCardLine {
                        icon: "hd_dot".into(),
                        color: "ColorWEST".into(),
                        text: "ETA T+04:12".into(),
                        scale: 0.4,
                    },
                ],
            },
            SwtCardSpec {
                card_xy: [2200.0, 4500.0],
                anchor_xy: None,
                anchor_icon: None,
                anchor_color: None,
                lines: vec![SwtCardLine {
                    icon: "o_armor".into(),
                    color: "ColorEAST".into(),
                    text: "Bravo Card Overlapping Origin".into(),
                    scale: 0.85,
                }],
            },
        ];

        let resp = execute_export_swt(
            &coord,
            ExportSwtRequest {
                title: "OPORD; TEST".into(),
                routes: dense_routes,
                cards,
                orbat: vec![SwtOrbatEntry {
                    package_name: "1ST PLATOON".into(),
                    side: "WEST".into(),
                    icon: "b_motor_inf".into(),
                    color: "ColorWEST".into(),
                    groups: vec!["Alpha 1".into(), "Alpha 2".into()],
                    unit_count: 16,
                    vehicle_assignment: "2x MRAP".into(),
                    task_summary: "Seize Hill 210".into(),
                    anchor_xy: None,
                }],
                copy_to_clipboard: false,
                draw_in_eden: false,
                ..Default::default()
            },
        )
        .expect("SWT export must succeed");

        assert!(resp.marker_count > 0 && resp.marker_count <= MAX_SWT_ITEMS);
        assert!(!resp.swt_clipboard_string.contains(';'));
        assert!(resp.swt_clipboard_string.contains("\"\"Quote"));
        assert!(
            resp.remaining_overlaps.is_empty(),
            "cards must be de-conflicted with zero overlaps, got: {:?}",
            resp.remaining_overlaps
        );
    }
}
