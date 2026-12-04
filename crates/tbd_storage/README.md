# tbd_storage

**Role:** `storage` (depends on: `tbd_protocol`)

The sole SQLite persistence firewall in `tbd_3den_tools` (`rusqlite` is allowed only here):

- `composition_library/`: Thread-safe `CompositionStore` over `tbd_3den_tools.db`, non-destructive `TBD_DB.db` migration, verified `PRAGMA user_version` pre-migration backups, path normalization, and size quota enforcement.
- `terrain_cache/`: Isolated per-world `WorldTileCache` under `tbd_terrain_cache/<world>.db` storing world metadata and `512m x 512m` terrain tiles.
- `agent_session_cache/`: Disposable `LogFingerprintCache` (`tbd_agent_cache.db`) storing directory-skip and per-file session summary caches for fast machine-wide agent log scanning.
