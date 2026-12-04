use crate::{TerrainWorld, world::split_quad};
use tbd_protocol::messages::terrain::{ObstacleCategory, StaticObstacle, WorldInitPayload};

#[test]
fn split_quad_and_missing_tiles_work_accurately() {
    assert!((split_quad(0.0, 10.0, 20.0, 30.0, 0.25, 0.25) - 7.5).abs() < 1e-9);
    assert!((split_quad(0.0, 10.0, 20.0, 30.0, 0.75, 0.75) - 22.5).abs() < 1e-9);

    let mut world = TerrainWorld::default();
    world.apply_world_init(
        WorldInitPayload {
            world_name: "GridTest".to_string(),
            world_size_m: 2048.0,
            native_grid_dim: 0,
            native_cell_m: 4.0,
            coarse_grid_dim: 0,
            coarse_elev_cm: Vec::new(),
            locations: Vec::new(),
            surfaces: Vec::new(),
            airports: Vec::new(),
            arterial_roads: Vec::new(),
        },
        Vec::new(),
    );
    let missing = world.missing_tiles_for_bbox(100.0, 100.0, 700.0, 700.0);
    assert_eq!(missing.len(), 4);
    assert!(world.obstacles().is_empty());

    let mut table = crate::ObstacleTable::default();
    table.insert(StaticObstacle {
        id: 7,
        category: ObstacleCategory::Tree,
        name: "t_pine".to_string(),
        pos_xy_asl: [100.0, 200.0, 5.0],
        radius_m: 2.3,
        phys_radius_m: 0.4,
        height_m: 14.0,
        yaw_deg: 0.0,
        enterable_positions: 0,
    });
    assert_eq!(table.len(), 1);
    assert_eq!(table.query_radius(100.0, 200.0, 5.0).len(), 1);
}
