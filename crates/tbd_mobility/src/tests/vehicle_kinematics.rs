//! Unit tests for Arma 3 PhysX longitudinal vehicle dynamics and speed curves.

use crate::{
    DerivedDynamics, RouteStation, eval_infantry_speed_ms, fallback_spec_from_classname,
    format_mmss, integrate_longitudinal_profile, steady_directional_speed_ms,
};
use tbd_protocol::messages::terrain::SurfaceClassPhysics;

fn default_surface() -> SurfaceClassPhysics {
    SurfaceClassPhysics {
        name: "grass".into(),
        rough: 0.04,
        max_speed_coef: 0.90,
        mu_lat: 0.85,
        is_water: false,
    }
}

#[test]
fn road_speed_exceeds_offroad_and_uphill_slows_vehicle() {
    let spec = fallback_spec_from_classname("B_MRAP_01_F");
    let dyn_p = DerivedDynamics::from_spec(&spec);
    let road_surf = SurfaceClassPhysics {
        name: "main_road".into(),
        rough: 0.004,
        max_speed_coef: 1.00,
        mu_lat: 1.00,
        is_water: false,
    };
    let off_surf = default_surface();

    let v_road = steady_directional_speed_ms(&dyn_p, &road_surf, true, 0.0, 0.0, 0.0, 5.0, false);
    let v_off = steady_directional_speed_ms(&dyn_p, &off_surf, false, 0.0, 0.0, 0.0, 5.0, false);
    let v_up = steady_directional_speed_ms(&dyn_p, &road_surf, true, 0.18, 0.0, 0.0, 5.0, false);

    assert!(
        v_road > v_off,
        "road {v_road} should exceed offroad {v_off}"
    );
    assert!(v_road > v_up, "flat {v_road} should exceed uphill {v_up}");
}

#[test]
fn infantry_load_and_uphill_penalties_behave_monotonically() {
    let light_flat = eval_infantry_speed_ms(10.0, 0.0, false, true);
    let heavy_flat = eval_infantry_speed_ms(38.0, 0.0, false, true);
    let light_up = eval_infantry_speed_ms(10.0, 0.25, false, true);
    assert!(light_flat > heavy_flat);
    assert!(light_flat > light_up);
}

#[test]
fn longitudinal_profile_integrates_distance_and_phase_ticks() {
    let spec = fallback_spec_from_classname("B_MRAP_01_F");
    let dyn_p = DerivedDynamics::from_spec(&spec);
    let stations: Vec<RouteStation> = (0..=40)
        .map(|i| RouteStation {
            x: 100.0 + (i as f64) * 50.0,
            y: 100.0,
            z: 20.0,
            v_cap_ms: dyn_p.max_speed_ms,
            rough: 0.01,
            mu_lat: 0.96,
            road_cat: 2,
            clearance_m: 10.0,
        })
        .collect();
    let prof = integrate_longitudinal_profile(&dyn_p, &stations, 1.6, 0.0);
    assert!((prof.distance_m - 2000.0).abs() < 1.0);
    assert!(prof.vehicle_halt_s > 60.0 && prof.vehicle_halt_s < 240.0);
    assert!(!prof.phase_ticks.is_empty());
    assert_eq!(format_mmss(125.0), "T+02:05");
}
