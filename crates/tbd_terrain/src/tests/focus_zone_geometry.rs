use crate::{TerrainWorld, build_focus_zone, inspect_zone_offline, point_in_zone};

#[test]
fn polygon_and_rectangle_focus_zone_containment_and_inspection() {
    let world = TerrainWorld::default();
    let poly = vec![
        [100.0, 100.0],
        [300.0, 100.0],
        [300.0, 300.0],
        [100.0, 300.0],
    ];
    let zone = build_focus_zone(&world, "obj", None, [0.0, 0.0], None, None, 0.0, &poly);
    assert!(point_in_zone(&zone, 200.0, 200.0));
    assert!(!point_in_zone(&zone, 50.0, 50.0));

    let inspected = inspect_zone_offline(&world, zone, 7);
    assert_eq!(inspected.elevation_grid_rows.len(), 7);
}
