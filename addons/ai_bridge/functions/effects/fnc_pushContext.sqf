#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_pushContext.sqf
    Author: Darkforce
    Description:
        Assembles the EditorContextSnapshot (camera, selection, explicit focus
        zone or derived effective zone, active sightline & viewshed probes) and
        pushes it to ai_bridge.push_context.
    Parameter(s): None (ignores arguments; also runs as a system and as the get_context RPC)
    Returns:
        HashMap: EditorContextSnapshot structure
*/

private _selection = call FUNC(collectSelection);

private _focusZone = STATE get "focusZone";
private _effectiveZone = if (isNil "_focusZone") then {
    [_selection get "entities"] call FUNC(deriveEffectiveZone)
} else {
    _focusZone
};
if ((_effectiveZone getOrDefault ["source", ""]) == "selection_bbox") then {
    private _center = _effectiveZone get "center_xy_asl";
    _center set [2, getTerrainHeightASL [_center select 0, _center select 1]];
};

private _ctx = createHashMapFromArray [
    ["is_3den", is3DEN],
    ["is_preview", is3DENPreview],
    ["world_name", worldName],
    ["world_size_m", worldSize],
    ["mission_name", missionName],
    ["tick_time", ROUND_TO(diag_tickTime,100)],
    ["camera", call FUNC(collectCameraSnapshot)],
    ["selected_counts", _selection get "counts"],
    ["selected", _selection get "entities"]
];

if (!isNil "_focusZone" && {_focusZone isEqualType createHashMap}) then {
    _ctx set ["focus_zone", _focusZone];
};
if (count _effectiveZone > 0) then {
    _ctx set ["effective_zone", _effectiveZone];
};

private _losProbe = STATE get "losProbe";
if (!isNil "_losProbe" && {_losProbe isEqualType createHashMap}) then {
    _ctx set ["active_los_probe", _losProbe];
};

private _vsProbe = STATE get "viewshedProbe";
if (!isNil "_vsProbe" && {_vsProbe isEqualType createHashMap}) then {
    _ctx set ["active_viewshed_probe", _vsProbe];
};

["ai_bridge.push_context", createHashMapFromArray [["context", _ctx]]] call EFUNC(main,callExtension);

_ctx
