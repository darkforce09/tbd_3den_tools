#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_initState.sqf
    Author: Darkforce
    Description:
        Declares the complete ai_bridge state schema in uiNamespace (session
        scoped; survives 3DEN mission reloads). Idempotent: merges missing
        defaults into an existing map. Optional keys are absent until set.
    State keys:
        activeOverlaySpecs  (Array):   DrawOverlay requests currently shown, for stash/restore
        overlayPolylines    (Array):   Local POLYLINE marker names owned by the overlay
        overlayPolySeq      (Number):  Running POLYLINE marker name counter
        viewshedRenderRays  (Array):   [[obs, hit, end, clear], ...] spokes of the viewshed probe
        ctxWasShown         (Boolean): 3DEN context menu visibility on the previous frame
        drainingRpcFrame    (Number):  diag_frameNo of the running fnc_drainPendingRpc (-1 idle); a stale frame means a handler died mid-drain
        lastInitWorld       (String):  World last pushed via terrain.init_world
        lastProbeRayTick    (Number):  diag_tickTime of the last live sightline ray
        askDialogPreset     (String):  Preset tag of the open Ask AI dialog
        focusZone           (HashMap): Optional explicit AI Focus Zone
        focusPreview        (Array):   Optional Alt+Shift+Drag rubber-band [startXY, curXY]
        losProbe            (HashMap): Optional Alt+Drag sightline probe snapshot
        viewshedProbe       (HashMap): Optional Alt+Click viewshed probe snapshot
        probeDragState      (Array):   Optional active gesture [shift, startXY, curXY, startScreen, dragging]
        lastRightClick      (Array):   Optional [menuData, clickAsl, mapOpen, tickTime] of the last context menu
        askDialogCursor     (HashMap): Optional cursor snapshot handed from the Ask AI dialog to sendAskEvent
        stashedOverlaySpecs (Array):   Optional overlay stashed across preview/save
        rpcMethods          (HashMap): RPC method -> function name (fnc_registerRpcMethods)
        externalTools       (HashMap): External mod tool name -> [description, schema, handler, timeout, source]
        instanceId          (String):  Process-unique bridge instance ID written to RPT
        rptSentinelLogged   (Boolean): Whether the startup RPT instance sentinel has been logged
        boundUiDisplays     (HashMap): Display IDD -> Display handle carrying a per-frame bridge tick
        uiContextPushedAt   (Number):  diag_tickTime of the last UI-tick context push
        attributesDialogScope (Array): [scope, module class] the attributes dialog was opened for
        myLobbySlot         (HashMap): Optional confirmed local MP lobby slot ref
    Cache keys:
        vehicleSpec   (HashMap): Class name -> VehiclePhysicsSpec
        modelBbox     (HashMap): Model path -> bounding data for terrain tile scans
        surfaceLookup (HashMap): Surface class -> surface index for terrain tile scans
        surfaceList   (Array):   Surface classes of the active world
        markerTables  (HashMap): Sweet Markers colour/marker class tables
    Parameter(s): None
    Returns: None
*/

private _state = uiNamespace getVariable [QGVAR(state), createHashMap];
_state merge [createHashMapFromArray [
    ["activeOverlaySpecs", []],
    ["overlayPolylines", []],
    ["overlayPolySeq", 0],
    ["viewshedRenderRays", []],
    ["ctxWasShown", false],
    ["drainingRpcFrame", -1],
    ["lastInitWorld", ""],
    ["lastProbeRayTick", -1],
    ["askDialogPreset", "custom"],
    ["rpcMethods", createHashMap],
    ["externalTools", createHashMap],
    ["instanceId", ""],
    ["rptSentinelLogged", false],
    ["boundUiDisplays", createHashMap],
    ["uiContextPushedAt", -1],
    ["attributesDialogScope", ["", ""]],
    ["caches", createHashMapFromArray [
        ["vehicleSpec", createHashMap],
        ["modelBbox", createHashMap],
        ["surfaceLookup", createHashMap],
        ["surfaceList", []],
        ["markerTables", createHashMap]
    ]]
], false];
uiNamespace setVariable [QGVAR(state), _state];
