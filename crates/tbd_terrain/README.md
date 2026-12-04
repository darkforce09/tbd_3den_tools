# tbd_terrain

**Role:** `engine` (depends on: `tbd_protocol`)

Pure zero-I/O spatial terrain and sightline engine for Arma 3 maps:

- `world/`: Passive `TerrainWorld` holding split-quad elevation grids, `512m x 512m` tiles, Structure-of-Arrays (`SoA`) `ObstacleTable`, `RoadTable`, and surface physics sampling.
- `formats/`: Pure binary decoders for unencrypted `.pbo` archives, `OPRW` `.wrp` heightmaps (with safe LZO1X-1 decompression), model footprint classification, and ESRI `roads.shp` / `roads.dbf`.
- `analysis/`: Pure 3D split-quad + cylinder raycasting, batch line-of-sight, 360-degree viewshed, hull-down reverse-slope overwatch ranking, whole-map topological digest, and 2D focus-zone inspection.

Contains zero SQLite, networking, locking, or live SQF RPC coupling.
