//! Adaptive RDP briefing compilation and `swt_markers_a3` clipboard array serialization.

use crate::compiler::marker_emitters::{CompiledPack, emit_card, emit_orbat_sidebar, emit_route};
use crate::compiler::polyline_and_label_layout::{
    DEFAULT_LINE_PITCH_M, SwtItem, SwtScale, audit_swt_text_overlaps, deconflict_cards, round1,
    sanitize_swt_text,
};
use crate::compiler::vanilla_marker_tables::SweetMarkerTables;
use crate::error::{Result, SweetMarkersError};
use std::collections::HashMap;
use tbd_protocol::messages::editor::{
    ExportSwtRequest, ExportSwtResponse, OverlayComment, OverlayMarker, OverlayPolyline,
};

/// Maximum marker count accepted by `swt_markers_a3`'s clipboard import handler.
pub const MAX_SWT_ITEMS: usize = 500;

/// Pure compilation output containing the protocol response plus optional 3DEN overlay primitives.
#[derive(Debug, Clone)]
pub struct CompiledSweetMarkers {
    /// Wire response payload (with `copied_to_arma_clipboard` initially `false`).
    pub response: ExportSwtResponse,
    /// Optional 3DEN overlay icon markers mirroring the compiled plan.
    pub eden_markers: Vec<OverlayMarker>,
    /// Optional 3DEN overlay polylines mirroring the compiled routes.
    pub eden_polylines: Vec<OverlayPolyline>,
    /// Optional 3DEN 3D comment pins mirroring card headers.
    pub eden_comments: Vec<OverlayComment>,
}

/// Compiles routes, tactical cards, and ORBAT sidebars into a semicolon-free `swt_markers_a3`
/// clipboard array (`<= MAX_SWT_ITEMS` markers) purely in memory.
pub fn compile_sweet_markers(
    tables: &SweetMarkerTables,
    mut req: ExportSwtRequest,
) -> Result<CompiledSweetMarkers> {
    deconflict_cards(&mut req.cards, 44.0, DEFAULT_LINE_PITCH_M);

    let mut eps = req.rdp_epsilon_m.max(4.0);
    let mut built = compile_once(&tables.colors, &tables.markers, &req, eps, false);
    for pass in 0..8 {
        if built.items.len() <= MAX_SWT_ITEMS {
            break;
        }
        eps *= 1.45;
        let compact_dashes = pass >= 3;
        built = compile_once(&tables.colors, &tables.markers, &req, eps, compact_dashes);
    }

    if built.items.len() > MAX_SWT_ITEMS {
        built.items.truncate(MAX_SWT_ITEMS);
    }

    let swt_string = format_swt_clipboard_array(&built.items);
    if swt_string.contains(';') {
        return Err(SweetMarkersError::SemicolonInvariantViolated);
    }

    let overlaps = audit_swt_text_overlaps(&built.items, 44.0, 118.0);

    Ok(CompiledSweetMarkers {
        response: ExportSwtResponse {
            swt_clipboard_string: swt_string,
            marker_count: built.items.len(),
            effective_rdp_epsilon_m: round1(eps),
            modset_color_count: tables.colors.len(),
            modset_marker_count: tables.markers.len(),
            copied_to_arma_clipboard: false,
            remaining_overlaps: overlaps,
        },
        eden_markers: built.eden_markers,
        eden_polylines: built.eden_polylines,
        eden_comments: built.eden_comments,
    })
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

    let mut pack = CompiledPack::new();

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

    for card in &req.cards {
        emit_card(&mut pack, card, &resolve_c, &resolve_m);
    }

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

fn fmt_num(v: f64) -> String {
    let r = (v * 100.0).round() / 100.0;
    if (r - r.round()).abs() < 1e-6 {
        format!("{}", r.round() as i64)
    } else {
        format!("{r}")
    }
}
