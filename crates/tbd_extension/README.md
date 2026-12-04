# `tbd_extension`

- **Role:** `ffi` (thin Arma 3 `callExtension` C ABI `cdylib` -> `tbd_3den_tools_x64.dll`)
- **Owns:** The four `#[unsafe(no_mangle)]` C ABI exports (`RVExtensionVersion`, `RVExtensionRegisterCallback`, `RVExtension`, `RVExtensionArgs`), panic catching (`catch_unwind`), and UTF-8-safe C buffer writing. This is the **only** crate in the workspace permitted to use `unsafe`.
- **Depends on:** `tbd_protocol`, `tbd_runtime`.
- **Forbidden:** Business logic, SQLite, HTTP servers, `tokio`, `agent-client-protocol`.
