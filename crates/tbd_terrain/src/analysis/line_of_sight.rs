//! Pure batch line-of-sight evaluation (`terrain.check_los`).

use crate::analysis::raycast_3d::raycast_3d;
use crate::error::{Result, TerrainError};
use crate::world::TerrainWorld;
use tbd_protocol::messages::terrain::{CheckLosRequest, LosRayQuery, LosRayResult};

/// Normalizes a [`CheckLosRequest`] (single `from_xy`/`to_xy` or batch `rays`) into concrete rays.
pub fn resolve_los_queries(req: &CheckLosRequest) -> Result<Vec<LosRayQuery>> {
    if !req.rays.is_empty() {
        return Ok(req.rays.clone());
    }
    let Some(from_xy) = req.from_xy else {
        return Err(TerrainError::InvalidInput(
            "check_los requires either 'rays' or both 'from_xy' and 'to_xy'".to_string(),
        ));
    };
    let Some(to_xy) = req.to_xy else {
        return Err(TerrainError::InvalidInput(
            "check_los requires 'to_xy'".to_string(),
        ));
    };
    Ok(vec![LosRayQuery {
        from_xy,
        to_xy,
        observer_h_agl: req.observer_h_agl,
        target_h_agl: req.target_h_agl,
    }])
}

/// Evaluates `queries` purely against `world` using split-quad + SoA cylinder raycasting.
pub fn evaluate_los_batch(
    world: &TerrainWorld,
    queries: &[LosRayQuery],
    include_trees: bool,
) -> Vec<LosRayResult> {
    queries
        .iter()
        .map(|q| {
            raycast_3d(
                world,
                q.from_xy,
                q.observer_h_agl,
                q.to_xy,
                q.target_h_agl,
                include_trees,
            )
        })
        .collect()
}
