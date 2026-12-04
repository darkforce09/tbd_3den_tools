# tbd_mobility

**Role:** `engine` (depends on: `tbd_protocol`, `tbd_terrain`)

Pure zero-I/O movement physics and tactical pathfinding engine:

- `distance_field/`: Exact linear-time $O(W \times H)$ separable 2D Meijster Euclidean Distance Transform (`meijster_edt_2d`).
- `kinematics/`: Newtonian power-grade speed equilibrium, Menger curvature, coupled forward-backward velocity integration, and class-name heuristic fallback specs.
- `ground_routing/`: Corridor-windowed obstacle/road distance field, Anisotropic Any-Angle Lazy Theta* continuous pathfinder, and 22-iteration obstacle-repulsive elastic smoothing.
- `rotary_routing/`: Rotor-clear `fast_lz`, LOS-masked `masked_lz`, concealed ground `dismount_rp`, terrain-masked NOE valley corridors, and multi-wave shuttle schedules.
- `tactical_planning/`: Multi-domain route dispatcher, objective arrival race matrix, and equal-time meeting-engagement clash-point solver.

Contains zero filesystem, SQLite, networking, locking, or live SQF RPC coupling.
