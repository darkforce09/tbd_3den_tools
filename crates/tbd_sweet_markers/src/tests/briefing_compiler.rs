//! Unit tests verifying semicolon sanitization, 2D card de-confliction, and 500-item budget enforcement.

use crate::{MAX_SWT_ITEMS, compile_sweet_markers, default_vanilla_marker_tables};
use tbd_protocol::messages::editor::{
    ExportSwtRequest, SwtCardLine, SwtCardSpec, SwtOrbatEntry, SwtRouteSpec,
};

#[test]
fn sanitizes_semicolons_deconflicts_overlaps_and_caps_at_500() {
    let tables = default_vanilla_marker_tables();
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

    let compiled = compile_sweet_markers(
        &tables,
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

    let resp = compiled.response;
    assert!(resp.marker_count > 0 && resp.marker_count <= MAX_SWT_ITEMS);
    assert!(!resp.swt_clipboard_string.contains(';'));
    assert!(resp.swt_clipboard_string.contains("\"\"Quote"));
    assert!(
        resp.remaining_overlaps.is_empty(),
        "cards must be de-conflicted with zero overlaps, got: {:?}",
        resp.remaining_overlaps
    );
    assert!(!compiled.eden_polylines.is_empty());
    assert!(!compiled.eden_markers.is_empty());
}
