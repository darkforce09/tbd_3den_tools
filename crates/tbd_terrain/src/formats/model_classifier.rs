//! Heuristic classifier mapping `.p3d` model paths to semantic obstacle categories and footprints.

use tbd_protocol::messages::terrain::ObstacleCategory;

/// Classified 3D cylinder footprint template for a `.p3d` model entry inside a `.wrp`.
#[derive(Debug, Clone)]
pub(crate) struct ModelTemplate {
    pub(crate) name: String,
    pub(crate) category: ObstacleCategory,
    pub(crate) radius_m: f64,
    pub(crate) phys_radius_m: f64,
    pub(crate) height_m: f64,
}

/// Classifies an Arma 3 `.p3d` model path into an [`ObstacleCategory`] and physical dimensions.
pub(crate) fn classify_model_path(path: &str) -> ModelTemplate {
    let low = path.to_ascii_lowercase().replace('/', "\\");
    let stem = low
        .rsplit('\\')
        .next()
        .unwrap_or(&low)
        .trim_end_matches(".p3d")
        .to_string();

    if stem.contains("pond") {
        return ModelTemplate {
            name: stem,
            category: ObstacleCategory::Pond,
            radius_m: 26.0,
            phys_radius_m: 26.0,
            height_m: 0.5,
        };
    }
    if stem.contains("clutter")
        || stem.contains("debris")
        || stem.contains("sidewalk")
        || stem.contains("pavement")
        || stem.contains("sign")
        || stem.contains("runway")
    {
        return ModelTemplate {
            name: stem,
            category: ObstacleCategory::Other,
            radius_m: 0.5,
            phys_radius_m: 0.0,
            height_m: 0.5,
        };
    }
    if low.contains("\\tree\\") || stem.starts_with("t_") || stem.contains("tree") {
        let is_stump = stem.contains("stub") || stem.contains("fallen");
        return ModelTemplate {
            name: stem,
            category: if is_stump {
                ObstacleCategory::Crushable
            } else {
                ObstacleCategory::Tree
            },
            radius_m: if is_stump { 1.4 } else { 2.3 },
            phys_radius_m: if is_stump { 0.45 } else { 0.40 },
            height_m: if is_stump { 1.4 } else { 14.0 },
        };
    }
    if low.contains("\\bush\\") || stem.starts_with("b_") || stem.contains("bush") {
        return ModelTemplate {
            name: stem,
            category: ObstacleCategory::Bush,
            radius_m: 1.3,
            phys_radius_m: 0.85,
            height_m: 2.1,
        };
    }
    if low.contains("rock") || stem.contains("boulder") || stem.contains("stone") {
        return ModelTemplate {
            name: stem,
            category: ObstacleCategory::Rock,
            radius_m: 2.8,
            phys_radius_m: 2.4,
            height_m: 3.2,
        };
    }
    if stem.contains("wall")
        || stem.contains("fence")
        || stem.contains("plet")
        || stem.contains("hbarrier")
        || stem.contains("cncbarrier")
    {
        let light_fence = stem.contains("plet")
            || stem.contains("wood")
            || stem.contains("wire")
            || stem.contains("fen");
        return ModelTemplate {
            name: stem,
            category: if light_fence {
                ObstacleCategory::Crushable
            } else {
                ObstacleCategory::Wall
            },
            radius_m: 1.9,
            phys_radius_m: if light_fence { 1.4 } else { 1.8 },
            height_m: 2.2,
        };
    }
    if stem.contains("pole") || stem.contains("powerline") || stem.contains("lamp") {
        return ModelTemplate {
            name: stem,
            category: ObstacleCategory::Pole,
            radius_m: 0.4,
            phys_radius_m: 0.32,
            height_m: 8.0,
        };
    }
    if low.contains("house")
        || low.contains("structures")
        || low.contains("buildings")
        || low.contains("castle")
        || stem.contains("factory")
        || stem.contains("barn")
        || stem.contains("shed")
        || stem.contains("church")
        || stem.contains("barracks")
        || stem.contains("hangar")
        || stem.contains("tower")
    {
        let big = stem.contains("factory") || stem.contains("hangar") || stem.contains("hall");
        return ModelTemplate {
            name: stem,
            category: ObstacleCategory::Building,
            radius_m: if big { 11.5 } else { 5.5 },
            phys_radius_m: if big { 10.0 } else { 4.8 },
            height_m: if big { 12.0 } else { 7.5 },
        };
    }

    ModelTemplate {
        name: stem,
        category: ObstacleCategory::Other,
        radius_m: 0.6,
        phys_radius_m: 0.0,
        height_m: 0.8,
    }
}
