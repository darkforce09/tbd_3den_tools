//! Real Virtuality split-quad elevation interpolation and default surface physics tables.

use tbd_protocol::messages::terrain::SurfaceClassPhysics;

/// Evaluates Arma 3's Real Virtuality split-quad triangular plane interpolation on `[0, 1]^2`.
#[inline]
pub fn split_quad(z00: f64, z10: f64, z01: f64, z11: f64, dx: f64, dy: f64) -> f64 {
    if dx + dy <= 1.0 {
        z00 + dx * (z10 - z00) + dy * (z01 - z00)
    } else {
        z11 + (1.0 - dx) * (z01 - z11) + (1.0 - dy) * (z10 - z11)
    }
}

/// Default fallback meadow grass surface physics when no modset `CfgSurfaces` table is loaded.
pub fn default_meadow_surface() -> SurfaceClassPhysics {
    SurfaceClassPhysics {
        name: "meadow_grass".to_string(),
        rough: 0.08,
        max_speed_coef: 0.90,
        mu_lat: 0.74,
        is_water: false,
    }
}

/// Canonical open-water surface entry (`surf_idx == 255` or elevation `< -0.25m`).
pub fn water_surface() -> SurfaceClassPhysics {
    SurfaceClassPhysics {
        name: "water".to_string(),
        rough: 0.25,
        max_speed_coef: 0.20,
        mu_lat: 0.40,
        is_water: true,
    }
}

/// Default surface table seeded before a live 3DEN `terrain.init_world` uploads modset `CfgSurfaces`.
pub fn default_surfaces() -> Vec<SurfaceClassPhysics> {
    vec![
        default_meadow_surface(),
        SurfaceClassPhysics {
            name: "tarmac".to_string(),
            rough: 0.01,
            max_speed_coef: 1.0,
            mu_lat: 0.98,
            is_water: false,
        },
        SurfaceClassPhysics {
            name: "packed_soil".to_string(),
            rough: 0.05,
            max_speed_coef: 0.96,
            mu_lat: 0.82,
            is_water: false,
        },
        SurfaceClassPhysics {
            name: "forest_floor".to_string(),
            rough: 0.12,
            max_speed_coef: 0.80,
            mu_lat: 0.65,
            is_water: false,
        },
        SurfaceClassPhysics {
            name: "mud_rock".to_string(),
            rough: 0.16,
            max_speed_coef: 0.82,
            mu_lat: 0.58,
            is_water: false,
        },
    ]
}
