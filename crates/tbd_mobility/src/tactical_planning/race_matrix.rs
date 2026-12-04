//! Objective arrival race matrix comparing opposing pre-resolved force packets.

use crate::error::{MobilityError, Result};
use crate::kinematics::format_mmss;
use crate::tactical_planning::route_dispatcher::{round1, solve_route_pure};
use tbd_protocol::messages::mobility::{
    ObjectiveRaceRow, RaceMatrixResponse, RaceObjectiveInput, RouteMode, SolveRouteRequest,
    VehiclePhysicsSpec,
};
use tbd_terrain::TerrainWorld;

/// Pre-resolved force packet with concrete [`VehiclePhysicsSpec`] ready for pure planning.
#[derive(Debug, Clone)]
pub struct ResolvedForceElement {
    /// Human-readable label (for example `"BLUFOR SUV Recon"`).
    pub label: String,
    /// Start `[x, y]` coordinates in meters.
    pub start_xy: [f64; 2],
    /// Resolved vehicle, aircraft, or infantry physics specification.
    pub spec: VehiclePhysicsSpec,
}

/// Computes an Objective Arrival Race Matrix comparing opposing force packets across all `objectives`.
pub fn compute_race_matrix(
    world: &TerrainWorld,
    side_a_forces: &[ResolvedForceElement],
    side_b_forces: &[ResolvedForceElement],
    objectives: &[RaceObjectiveInput],
) -> Result<RaceMatrixResponse> {
    if objectives.is_empty() {
        return Err(MobilityError::InvalidArguments(
            "race_matrix requires at least one objective".into(),
        ));
    }
    if side_a_forces.is_empty() || side_b_forces.is_empty() {
        return Err(MobilityError::InvalidArguments(
            "side_a_forces and side_b_forces must both be non-empty".into(),
        ));
    }

    let mut rows = Vec::with_capacity(objectives.len());
    for obj in objectives {
        let (a_best_lbl, a_best_s, a_gnd_s) =
            eval_fastest_packet(world, side_a_forces, obj.xy, obj.cap_radius_m)?;
        let (b_best_lbl, b_best_s, b_gnd_s) =
            eval_fastest_packet(world, side_b_forces, obj.xy, obj.cap_radius_m)?;

        let first = if a_best_s <= b_best_s {
            "SIDE_A"
        } else {
            "SIDE_B"
        };
        let gnd_winner = match (a_gnd_s, b_gnd_s) {
            (Some(ga), Some(gb)) => {
                if ga <= gb {
                    "SIDE_A"
                } else {
                    "SIDE_B"
                }
            }
            _ => "N/A",
        };

        rows.push(ObjectiveRaceRow {
            objective_id: obj.id.clone(),
            objective_name: obj.name.clone(),
            side_a_fastest: format!("{a_best_lbl} @ {}", format_mmss(a_best_s)),
            side_a_fastest_s: round1(a_best_s),
            side_a_fastest_ground_s: a_gnd_s.map(round1),
            side_b_fastest: format!("{b_best_lbl} @ {}", format_mmss(b_best_s)),
            side_b_fastest_s: round1(b_best_s),
            side_b_fastest_ground_s: b_gnd_s.map(round1),
            first_to_arrive: first.to_string(),
            advantage_seconds: round1((b_best_s - a_best_s).abs()),
            ground_only_winner: gnd_winner.to_string(),
        });
    }

    Ok(RaceMatrixResponse { rows })
}

fn eval_fastest_packet(
    world: &TerrainWorld,
    forces: &[ResolvedForceElement],
    goal_xy: [f64; 2],
    cap_radius_m: f64,
) -> Result<(String, f64, Option<f64>)> {
    let mut best_label = String::from("Unknown");
    let mut best_s = f64::INFINITY;
    let mut best_gnd: Option<f64> = None;

    for f in forces {
        let req = SolveRouteRequest {
            class_name: f.spec.class_name.clone(),
            entity_id: None,
            physics_override: Some(f.spec.clone()),
            start_xy: Some(f.start_xy),
            goal_xy,
            cap_radius_m,
            mode: RouteMode::Terrain,
            threat_origins: Vec::new(),
            infantry_gear_kg: 16.0,
            cold_start_s: None,
            compare_road_baseline: false,
            draw_in_eden: false,
            draw_color: String::new(),
        };
        let res = solve_route_pure(world, &f.spec, f.start_xy, &req);
        if !res.reachable {
            continue;
        }
        let sim_low = res.spec.simulation.to_ascii_lowercase();
        let is_air = sim_low.contains("heli") || sim_low.contains("airplane");
        if res.lead_boots_s < best_s {
            best_s = res.lead_boots_s;
            best_label = f.label.clone();
        }
        if !is_air && best_gnd.is_none_or(|g| res.lead_boots_s < g) {
            best_gnd = Some(res.lead_boots_s);
        }
    }

    if !best_s.is_finite() {
        return Err(MobilityError::InvalidArguments(
            "no force element could reach objective".into(),
        ));
    }
    Ok((best_label, best_s, best_gnd))
}
