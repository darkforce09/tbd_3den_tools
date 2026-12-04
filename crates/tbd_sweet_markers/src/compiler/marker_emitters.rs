//! Route, tactical card, and ORBAT sidebar emitters producing both `swt_markers_a3`
//! items and matching 3DEN overlay primitives.

use crate::compiler::polyline_and_label_layout::{
    DEFAULT_LINE_PITCH_M, SwtItem, SwtScale, rdp_simplify, round1, round2, sanitize_swt_text,
};
use tbd_protocol::messages::editor::{
    OverlayComment, OverlayMarker, OverlayPolyline, SwtCardSpec, SwtOrbatEntry, SwtRouteSpec,
};

/// Mutable accumulation buffer filled during a single compilation pass.
pub(crate) struct CompiledPack {
    pub(crate) items: Vec<SwtItem>,
    pub(crate) eden_markers: Vec<OverlayMarker>,
    pub(crate) eden_polylines: Vec<OverlayPolyline>,
    pub(crate) eden_comments: Vec<OverlayComment>,
}

impl CompiledPack {
    pub(crate) fn new() -> Self {
        Self {
            items: Vec::new(),
            eden_markers: Vec::new(),
            eden_polylines: Vec::new(),
            eden_comments: Vec::new(),
        }
    }
}

pub(crate) fn emit_route(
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

pub(crate) fn emit_card(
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
                color: a_col_name,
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

pub(crate) fn emit_orbat_sidebar(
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

fn compass_dir(x0: f64, y0: f64, x1: f64, y1: f64) -> f64 {
    (x1 - x0).atan2(y1 - y0).to_degrees().rem_euclid(360.0)
}
