#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_init3DEN.sqf
    Author: Darkforce
    Description:
        Idempotent AI Bridge 3DEN lifecycle entry (Cfg3DEN events and preInit):
        runs the main lifecycle entry, ensures state and the RPC method table,
        subscribes to extension wakeups and editor display readiness, applies the
        bridge configuration and, inside the editor, registers the per-frame
        systems and renderers, syncs the world to the Rust spatial cache, and
        pushes a fresh editor context.
    Parameter(s): None
    Returns: None
*/

call (uiNamespace getVariable QEFUNC(main,init3DEN));

call FUNC(initState);
call FUNC(registerRpcMethods);
["ai_bridge.wakeup", QUOTE(ADDON), QFUNC(drainPendingRpc)] call EFUNC(main,subscribe);
["main.editorDisplayReady", QUOTE(ADDON), QFUNC(bindEditorInput)] call EFUNC(main,subscribe);

call FUNC(configureBridge);

if (!is3DEN) exitWith {};

{
    _x call EFUNC(main,registerSystem);
} forEach [
    ["ai_bridge.context_menu_capture", QFUNC(tickContextMenuCapture), 0],
    ["ai_bridge.probe_drag", QFUNC(tickProbeDrag), 0],
    ["ai_bridge.world_init_sync", QFUNC(tickWorldInitSync), 0.015],
    ["ai_bridge.rpc_drain", QFUNC(drainPendingRpc), 0.015],
    ["ai_bridge.context_refresh", QFUNC(pushContext), 0.8]
];

{
    _x call EFUNC(main,registerRenderer);
} forEach [
    ["ai_bridge.focus_preview", QFUNC(drawFocusPreview)],
    ["ai_bridge.focus_zone", QFUNC(drawFocusZone)],
    ["ai_bridge.viewshed", QFUNC(drawViewshedProbe)],
    ["ai_bridge.sightline", QFUNC(drawSightlineProbe)]
];

call FUNC(tickWorldInitSync);
call FUNC(pushContext);
