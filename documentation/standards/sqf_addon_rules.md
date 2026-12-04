# SQF Addon Architecture & Layering Rules

Every rule below is enforced automatically in CI by `cargo xtask check laws` alongside `hemtt check`.

## 1. Addon DAG & Firewalls

- **One-way addon DAG:** `cso -> main`, `library -> main, cso`, `ai_bridge -> main, cso, library`. Cross-component `EFUNC(<target>, ...)` calls are only allowed when `tbd_3den_tools_<target>` appears in the caller's `CfgPatches` `requiredAddons[]`.
- **Single IPC boundary:** `callExtension` is allowed only under `addons/main/functions/ipc/`. Every other component invokes `EFUNC(main,callExtension)`.
- **One state home per component:** Session-scoped state lives in a single `uiNamespace` HashMap accessed via `STATE` and declared (keys + defaults) in `functions/state/fnc_initState.sqf`. Direct `uiNamespace`/`missionNamespace`/`profileNamespace`/`localNamespace` `setVariable` calls and direct reads of the mod's own `QGVAR`/`QEGVAR` keys are restricted to `state/fnc_initState.sqf` and `main` infrastructure (`ipc`, `events`, `scheduler`, `handlers`). Direct `GVAR(x) = ...` assignments are forbidden in `functions/`. Every `STATE` and `CACHE`/`CACHE_SET` key must be declared in the component's `fnc_initState.sqf` header.

## 2. Function Role Folders & Firewalls

Every SQF function sits one per file at `addons/<component>/functions/<role>/fnc_<name>.sqf` (zero loose files in `functions/`) and is compiled via a matching `PREP_SUB(<role>,<name>);` entry in `XEH_PREP.hpp` (bare `PREP(` is forbidden).

| Role Folder | Allowed Components | Responsibility | Forbidden |
|---|---|---|---|
| `state/` | Any | Declares the component's `STATE` schema (`fnc_initState.sqf`) | — |
| `queries/` | Any | Reads engine/3DEN/config data into plain arrays/HashMaps | Editor/UI/world mutations, `callExtension`, `STATE set`/`deleteAt` (only `CACHE`/`CACHE_SET` memo caches) |
| `transforms/` | Any | Pure data-in -> data-out maths, geometry, formatting | Any engine, 3DEN, UI, namespace, `STATE`/`CACHE`, or `callExtension` command |
| `effects/` | Any | Mutates 3DEN/world/UI, renders 2D/3D overlays, sends IPC via `main` | Direct `callExtension` |
| `systems/` | Any | Per-frame ticks registered with `EFUNC(main,registerSystem)` | Direct `callExtension` |
| `handlers/` | Any | `Cfg3DEN` lifecycle hooks, editor input, menu/event entry points | Direct `callExtension` |
| `ui/` | Any | Dialog creation, rendering, and control callbacks | Direct `callExtension` |
| `rpc/` | `ai_bridge` | Data-driven RPC method table, router, drain, and wire adapters | Direct `callExtension` |
| `ipc/`, `events/`, `scheduler/` | `main` only | Extension IPC, keyed event bus, once-per-frame system & renderer scheduler | — |

## 3. Structural & Contract Laws

1. **File Length Cap:** Every SQF function file is `<= 250` lines.
2. **PREP Parity:** Every `functions/<role>/fnc_<name>.sqf` has exactly one `PREP_SUB(<role>,<name>);` in `XEH_PREP.hpp` and vice versa.
3. **RPC Contract Parity:** The set of method literals passed to `call_sqf("...")` in `crates/tbd_runtime/src` must exactly equal the method keys registered in `addons/ai_bridge/functions/rpc/fnc_registerRpcMethods.sqf`, and every registered handler must have a `PREP_SUB` entry.
4. **Wire Adapters:** RPC-only functions take the request DTO HashMap directly; functions shared with non-RPC callers keep typed parameters and are wrapped by a thin `rpc/fnc_rpc<Method>.sqf` adapter.
