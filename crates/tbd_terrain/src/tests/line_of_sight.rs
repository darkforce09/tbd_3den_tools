use crate::{TerrainWorld, compute_viewshed, raycast_3d};
use tbd_protocol::messages::terrain::{
    ObstacleCategory, StaticObstacle, TerrainTileData, ViewshedRequest, WorldInitPayload,
};

#[test]
fn raycast_detects_soa_building_obstruction_and_viewshed_runs() {
    let mut world = TerrainWorld::default();
    world.apply_world_init(
        WorldInitPayload {
            world_name: "TestMap".to_string(),
            world_size_m: 2048.0,
            native_grid_dim: 256,
            native_cell_m: 8.0,
            coarse_grid_dim: 2,
            coarse_elev_cm: vec![1000, 1000, 1000, 1000],
            locations: Vec::new(),
            surfaces: Vec::new(),
            airports: Vec::new(),
            arterial_roads: Vec::new(),
        },
        vec![TerrainTileData {
            tile_x: 0,
            tile_y: 0,
            origin_xy: [0.0, 0.0],
            step_m: 64.0,
            samples_per_axis: 9,
            elev_cm: vec![1000; 81],
            surf_idx: vec![0; 81],
            roads: Vec::new(),
            obstacles: vec![StaticObstacle {
                id: 1,
                category: ObstacleCategory::Building,
                name: "Land_House_Test".to_string(),
                pos_xy_asl: [200.0, 100.0, 10.0],
                radius_m: 10.0,
                phys_radius_m: 9.0,
                height_m: 12.0,
                yaw_deg: 0.0,
                enterable_positions: 4,
            }],
        }],
    );

    let blocked = raycast_3d(&world, [100.0, 100.0], 1.8, [300.0, 100.0], 1.5, true);
    assert!(!blocked.clear);
    assert_eq!(blocked.blocker_type, "building");
    assert_eq!(blocked.blocker_name, "Land_House_Test");

    let clear = raycast_3d(&world, [100.0, 200.0], 1.8, [300.0, 200.0], 1.5, true);
    assert!(clear.clear);

    let vs = compute_viewshed(
        &world,
        &ViewshedRequest {
            observer_xy: [100.0, 100.0],
            observer_h_agl: 1.8,
            target_h_agl: 1.5,
            max_range_m: 150.0,
            step_m: 50.0,
            include_trees: true,
        },
    );
    assert!(vs.visible_fraction > 0.0);
    assert_eq!(vs.sectors.len(), 8);
}
