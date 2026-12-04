//! Unit tests for ground routing, rotary LZ/NOE planning, race matrix, and clash points.

use crate::{
    ResolvedForceElement, compute_clash_points, compute_race_matrix, fallback_spec_from_classname,
    find_landing_zones, solve_route_pure,
};
use tbd_protocol::messages::mobility::{RaceObjectiveInput, RouteMode, SolveRouteRequest};
use tbd_protocol::messages::terrain::{
    ObstacleCategory, StaticObstacle, TerrainTileData, WorldInitPayload,
};
use tbd_terrain::TerrainWorld;

fn synthetic_flat_world() -> TerrainWorld {
    let mut world = TerrainWorld::default();
    let dim = 65_usize;
    world.apply_world_init(
        WorldInitPayload {
            world_name: "MobilityTestWorld".into(),
            world_size_m: 2048.0,
            native_grid_dim: dim,
            native_cell_m: 32.0,
            coarse_grid_dim: dim,
            coarse_elev_cm: vec![2500_i32; dim * dim],
            locations: Vec::new(),
            surfaces: Vec::new(),
            airports: Vec::new(),
            arterial_roads: Vec::new(),
        },
        vec![TerrainTileData {
            tile_x: 1,
            tile_y: 1,
            origin_xy: [512.0, 512.0],
            step_m: 16.0,
            samples_per_axis: 0,
            elev_cm: Vec::new(),
            surf_idx: Vec::new(),
            obstacles: vec![StaticObstacle {
                id: 1,
                category: ObstacleCategory::Building,
                name: "Land_House".into(),
                pos_xy_asl: [750.0, 750.0, 25.0],
                radius_m: 12.0,
                phys_radius_m: 12.0,
                height_m: 10.0,
                yaw_deg: 0.0,
                enterable_positions: 0,
            }],
            roads: Vec::new(),
        }],
    );
    world
}

#[test]
fn ground_route_navigates_around_building_obstacle() {
    let world = synthetic_flat_world();
    let spec = fallback_spec_from_classname("B_MRAP_01_F");
    let req = SolveRouteRequest {
        class_name: spec.class_name.clone(),
        entity_id: None,
        physics_override: Some(spec.clone()),
        start_xy: Some([550.0, 750.0]),
        goal_xy: [950.0, 750.0],
        cap_radius_m: 15.0,
        mode: RouteMode::Terrain,
        threat_origins: Vec::new(),
        infantry_gear_kg: 16.0,
        cold_start_s: Some(1.6),
        compare_road_baseline: true,
        draw_in_eden: false,
        draw_color: String::new(),
    };
    let res = solve_route_pure(&world, &spec, [550.0, 750.0], &req);
    assert!(res.reachable);
    assert!(res.distance_m >= 390.0);
    assert!(res.lead_boots_s > 10.0);
    assert!(res.points.len() >= 2);
}

#[test]
fn helicopter_route_and_landing_zone_scan_succeed() {
    let world = synthetic_flat_world();
    let lzs = find_landing_zones(&world, [750.0, 750.0], Some([200.0, 200.0]), 20.0, &[]);
    assert!(lzs.fast_lz.clear_radius_m >= 15.0);

    let heli = fallback_spec_from_classname("B_Heli_Transport_01_F");
    let req = SolveRouteRequest {
        class_name: heli.class_name.clone(),
        entity_id: None,
        physics_override: Some(heli.clone()),
        start_xy: Some([200.0, 200.0]),
        goal_xy: [900.0, 900.0],
        cap_radius_m: 15.0,
        mode: RouteMode::Tactical,
        threat_origins: vec![[500.0, 900.0]],
        infantry_gear_kg: 16.0,
        cold_start_s: Some(18.0),
        compare_road_baseline: false,
        draw_in_eden: false,
        draw_color: String::new(),
    };
    let res = solve_route_pure(&world, &heli, [200.0, 200.0], &req);
    assert!(res.reachable);
    assert!(res.helicopter.is_some());
}

#[test]
fn race_matrix_and_clash_points_compute_symmetrically() {
    let world = synthetic_flat_world();
    let mrap = fallback_spec_from_classname("B_MRAP_01_F");
    let force_a = ResolvedForceElement {
        label: "BLUFOR".into(),
        start_xy: [300.0, 750.0],
        spec: mrap.clone(),
    };
    let force_b = ResolvedForceElement {
        label: "OPFOR".into(),
        start_xy: [1200.0, 750.0],
        spec: mrap,
    };

    let matrix = compute_race_matrix(
        &world,
        std::slice::from_ref(&force_a),
        std::slice::from_ref(&force_b),
        &[RaceObjectiveInput {
            id: "alpha".into(),
            name: "Alpha".into(),
            xy: [600.0, 750.0],
            cap_radius_m: 20.0,
        }],
    )
    .unwrap();
    assert_eq!(matrix.rows.len(), 1);
    assert_eq!(matrix.rows[0].first_to_arrive, "SIDE_A");

    let clashes = compute_clash_points(&world, &force_a, &force_b, 10.0, 200.0);
    assert!(!clashes.clash_points.is_empty());
}
