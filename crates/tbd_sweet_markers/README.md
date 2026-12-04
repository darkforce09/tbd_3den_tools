# `tbd_sweet_markers`

- **Role:** `domain` (zero I/O, pure briefing & Sweet Markers compiler)
- **Owns:** `swt_markers_a3` briefing & Squad/Vehicle ORBAT compiler (`MAX_SWT_ITEMS = 500`), Ramer-Douglas-Peucker polyline simplification, 2D AABB card de-confliction and text-overlap auditing, semicolon-free clipboard array formatting, and default vanilla `CfgMarkerColors` / `CfgMarkers` index tables.
- **Depends on:** `tbd_protocol`.
- **Forbidden:** I/O, SQLite, HTTP, `tokio`, `agent-client-protocol`, `tbd_runtime`.
