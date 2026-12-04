use super::TestDir;
use crate::{WorldTileCache, sanitize_world_filename};
use tbd_protocol::messages::terrain::{TerrainTileData, WorldInitPayload};

#[test]
fn terrain_tile_cache_persists_world_init_and_tiles() {
    let dir = TestDir::new("world_tile_cache");
    let cache = WorldTileCache::new(&dir.path);
    assert_eq!(
        sanitize_world_filename("CUP Chernarus/A3"),
        "cup_chernarus_a3"
    );

    let init = WorldInitPayload {
        world_name: "Altis".to_string(),
        world_size_m: 30_720.0,
        native_grid_dim: 4096,
        native_cell_m: 7.5,
        coarse_grid_dim: 2,
        coarse_elev_cm: vec![1000, 2000, 1500, 2500],
        locations: Vec::new(),
        surfaces: Vec::new(),
        airports: Vec::new(),
        arterial_roads: Vec::new(),
    };
    cache.save_world_init(&init).unwrap();
    let loaded_init = cache.load_world_init("Altis").unwrap().unwrap();
    assert_eq!(loaded_init.world_name, "Altis");
    assert_eq!(loaded_init.coarse_elev_cm.len(), 4);

    let tile = TerrainTileData {
        tile_x: 2,
        tile_y: 3,
        origin_xy: [1024.0, 1536.0],
        step_m: 64.0,
        samples_per_axis: 9,
        elev_cm: vec![500; 81],
        surf_idx: vec![0; 81],
        roads: Vec::new(),
        obstacles: Vec::new(),
    };
    cache.save_tiles("Altis", &[tile]).unwrap();
    let loaded_tiles = cache.load_all_tiles("Altis").unwrap();
    assert_eq!(loaded_tiles.len(), 1);
    assert_eq!((loaded_tiles[0].tile_x, loaded_tiles[0].tile_y), (2, 3));
}
