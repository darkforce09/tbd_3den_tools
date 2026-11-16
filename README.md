# TBD 3den Tools

Eden Editor suite for mission optimization and cross-mission composition management in Arma 3 (`2.18+`, requires `@CBA_A3` `3.18+`).

## Features

### Custom Simple Objects (CSO)
Converts placed Eden objects into Simple Objects to improve mission frame rates while keeping missions editable.
*   **Mass Conversion**: Handles thousands of placed objects in a single pass.
*   **Attributes**:
    *   **Align to Terrain**: Tilts simple objects to match terrain slope.
    *   **Force Super Simple**: Removes physics (visual-only) for maximum frame rate; keeps basic collision when unchecked.
    *   **Create Locally**: Spawns objects client-side for zero network overhead, or globally when unchecked.
*   **Non-Destructive**: Compacted Game Logic entities restore back into editable Eden objects with layers and textures intact. Existing saved missions (`mission.sqm`) remain 100% compatible.

### Global Composition Library
Persistent library for saving and organizing compositions across missions.
*   **SQLite Storage**: Backed by the `tbd_3den_tools_x64.dll` Rust extension (`tbd_3den_tools.db`).
*   **Automatic Database Upgrade**: Existing `TBD_DB.db` composition libraries are automatically copied and migrated to `tbd_3den_tools.db` on first load while keeping `TBD_DB.db` untouched on disk as a backup.
*   **Exact Positioning & Organization**: Preserves world-space coordinates, folders, inline renaming, and live search.

### Development Utilities
*   **Clipboard Export**: Exports standalone SQF spawn scripts or raw object arrays to the clipboard.
*   **Game Logic Spawner**: Compacts marked objects into a self-contained Game Logic entity that spawns Simple Objects at mission start without requiring the mod on servers or clients.

## Usage

### Optimization
1.  Select objects in Eden.
2.  Enable **"Create as simple object?"** in Object Attributes (**State Special**).
3.  Open **TBD Tools > CSO Operations** in the Eden menu bar.

### Global Library
1.  Open **TBD Tools > TBD Global Library (Saved Groups)** (or right-click selected entities and choose **Save to Library**).
2.  **Save**: Select entities in Eden, enter a composition name, and click **SAVE**.
3.  **Load**: Select a saved composition in the tree and click **LOAD**.

## Building from Source

Modular CBA/XEH SQF addons live under `addons/` (`main`, `cso`, `library`), CBA compile-time macro headers in `include/x/cba/`, the Rust workspace in `crates/` (`protocol`, `core`, `extension`), the IPC JSON Schema in `schemas/ipc_protocol.schema.json`, and HEMTT packaging in `.hemtt/`. The Rust toolchain is pinned in `rust-toolchain.toml` and installed automatically by `rustup`.

### Complete Windows Build

Install [Rust](https://rustup.rs/) with the 64-bit Windows MSVC toolchain and Visual Studio C++ Build Tools, plus [HEMTT](https://hemtt.dev/) (**1.23.1**) on `PATH`. From the repository root:

```bat
build.bat
```

The script compiles `tbd_3den_tools_x64.dll`, stages it at the repository root, and runs `hemtt build`.

### Linux Cross-Compilation

Install Rust, HEMTT (**1.23.1**), and a MinGW-w64 C toolchain providing `x86_64-w64-mingw32-gcc` and `x86_64-w64-mingw32-ar` on `PATH`. From the repository root:

```sh
./build.sh
```

A native Linux Cargo build produces a Linux `.so` rather than the Windows DLL required by Arma 3; `./build.sh` cross-compiles `tbd_3den_tools_x64.dll` for `x86_64-pc-windows-gnu` and runs `hemtt build`.

### Build Output

Both `build.bat` and `./build.sh` write the complete local mod to **`.hemttout/build/`**: `tbd_3den_tools_main.pbo`, `tbd_3den_tools_cso.pbo`, and `tbd_3den_tools_library.pbo` inside `addons/`, with `tbd_3den_tools_x64.dll`, `mod.cpp`, `README.md`, `LICENSE.md`, and `AUTHORS.txt` at the mod root. Direct `hemtt build` requires `tbd_3den_tools_x64.dll` already staged at the repository root; the post-build hook fails the build if it is missing.

### Checks and CI

Run all verification gates from the repository root:

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
hemtt check
```

If you modify IPC protocol types in `crates/protocol`, regenerate the committed JSON Schema with:

```sh
UPDATE_SCHEMA=1 cargo test -p tbd_protocol --locked
```

The CI workflow (`.github/workflows/ci.yml`) runs Rust formatting, Clippy, unit/migration/schema tests, `hemtt check` (`1.23.1`), and `./build.sh` on Linux, and builds and uploads the `@tbd_3den_tools` Windows mod artifact (`tbd_3den_tools`) on Windows.

## Installation

1.  Subscribe to and enable **`@CBA_A3`** in the Arma 3 Launcher.
2.  Download and extract the CI workflow's `tbd_3den_tools` artifact, or copy `.hemttout/build/` into a local `@tbd_3den_tools` folder.
3.  Add `@tbd_3den_tools` to the Arma 3 Launcher as a local mod and enable it alongside `@CBA_A3`. Keep `tbd_3den_tools_x64.dll` at the mod root alongside `mod.cpp` and `addons/`. If Windows blocks the DLL, right-click it, open **Properties**, and check **Unblock**.

## Credits

*   **Author**: Darkforce
*   **Coding Help**: Antigravity
*   **License**: [APL-SA](LICENSE.md)
