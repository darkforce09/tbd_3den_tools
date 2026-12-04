#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_registerRpcMethods.sqf
    Author: Darkforce
    Description:
        Registers the Rust -> SQF RPC method table (method name -> function name).
        Every target is called as [_params] with the request DTO HashMap. The
        method set must equal the call_sqf(...) names in crates/tbd_runtime
        (verified by cargo xtask check laws).
    Parameter(s): None
    Returns: None
*/

STATE set ["rpcMethods", createHashMapFromArray [
    ["collect_world_init", QFUNC(collectWorldInit)],
    ["scan_tiles",         QFUNC(scanTerrainTiles)],
    ["check_los",          QFUNC(checkLosRays)],
    ["get_context",        QFUNC(pushContext)],
    ["set_focus_zone",     QFUNC(rpcSetFocusZone)],
    ["inspect_zone",       QFUNC(rpcInspectZone)],
    ["draw_overlay",       QFUNC(drawOverlay)],
    ["clear_overlay",      QFUNC(rpcClearOverlay)],
    ["apply_ops",          QFUNC(applyOps)],
    ["vehicle_spec",       QFUNC(inspectVehicleClass)],
    ["search_assets",      QFUNC(searchAssets)],
    ["swt_tables",         QFUNC(collectMarkerTables)],
    ["copy_clipboard",     QFUNC(rpcCopyClipboard)],
    ["focus_camera",       QFUNC(focusCamera)],
    ["entity_info",        QFUNC(entityInfo)],
    ["discover_forces",    QFUNC(discoverForces)],
    ["discover_orbat",     QFUNC(discoverOrbat)],
    ["session_control",    QFUNC(sessionControl)],
    ["eval_sqf",           QFUNC(evalSqf)],
    ["list_displays",      QFUNC(listDisplays)],
    ["inspect_display",    QFUNC(inspectDisplay)],
    ["ui_interact",        QFUNC(uiInteract)],
    ["lobby_get_state",    QFUNC(lobbyGetState)],
    ["lobby_prepare_slot", QFUNC(lobbyPrepareSlot)],
    ["lobby_confirm_slot", QFUNC(lobbyConfirmSlot)],
    ["lobby_continue",     QFUNC(lobbyContinue)],
    ["invoke_external_tool", QFUNC(rpcInvokeExternalTool)],
    ["editor_list_menu",     QFUNC(editorListMenu)],
    ["editor_invoke_menu",   QFUNC(editorInvokeMenu)],
    ["editor_asset_browser", QFUNC(editorAssetBrowser)],
    ["editor_set_asset_mode", QFUNC(editorSetAssetMode)],
    ["attributes_list",      QFUNC(attributesList)],
    ["attributes_get",       QFUNC(attributesGet)],
    ["attributes_set",       QFUNC(attributesSet)],
    ["attributes_dialog",    QFUNC(attributesDialog)],
    ["menu_get_state",       QFUNC(menuGetState)],
    ["menu_activate",        QFUNC(menuActivate)],
    ["menu_select_row",      QFUNC(menuSelectRow)],
    ["menu_fill_dialog",     QFUNC(menuFillDialog)],
    ["settings_categories",  QFUNC(settingsCategories)],
    ["settings_open",        QFUNC(settingsOpen)],
    ["settings_get",         QFUNC(settingsGet)],
    ["settings_apply",       QFUNC(settingsApply)],
    ["settings_close",       QFUNC(settingsClose)]
]];
