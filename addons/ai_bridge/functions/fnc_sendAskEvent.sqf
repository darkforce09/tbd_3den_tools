#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_sendAskEvent.sqf
    Author: Darkforce
    Description:
        Packages an interactive "Ask AI" prompt together with exact cursor
        coordinates, terrain slope/surface, hovered entity, 50m local cover
        counts, selection counts, active focus zone, and sightline/viewshed
        probes, pushing it to ai_bridge.push_event for /events/wait consumers
        and optional local webhooks.
    Parameter(s):
        _promptText (String): User instruction or preset prompt
        _targetChat (String): "active" or "new"
        _presetKind (String): "custom", "analyze", "route", "overwatch", or "focus_zone"
    Returns: None
*/

params [
    ["_promptText", "", [""]],
    ["_targetChat", "active", [""]],
    ["_presetKind", "custom", [""]]
];

private _trimmed = trim _promptText;
if (_trimmed == "") then {
    _trimmed = switch (_presetKind) do {
        case "analyze": { localize LSTRING(Preset_Analyze) };
        case "route": { localize LSTRING(Preset_Route) };
        case "overwatch": { localize LSTRING(Preset_Overwatch) };
        default { "" };
    };
};
if (_trimmed == "") exitWith {
    if (is3DEN) then {
        ["3DENNotification", [localize LSTRING(Msg_EmptyPrompt), 1]] call BIS_fnc_3DENNotification;
    };
};

// Resolve cursor snapshot from openAskDialog, recent right-click, or current mouse position.
private _cursorBundle = uiNamespace getVariable QGVAR(askDialogCursor);
uiNamespace setVariable [QGVAR(askDialogCursor), nil];

if (isNil "_cursorBundle" || {!(_cursorBundle isEqualType createHashMap)}) then {
    private _rcSnap = uiNamespace getVariable QGVAR(lastRightClick);
    private _cAsl = [0, 0, 0];
    private _mOpen = false;
    if (!isNil "_rcSnap" && {_rcSnap isEqualType []} && {count _rcSnap >= 4} && {(diag_tickTime - (_rcSnap select 3)) <= 4.0}) then {
        _cAsl = _rcSnap select 1;
        _mOpen = _rcSnap select 2;
    } else {
        disableSerialization;
        private _disp = findDisplay 313;
        private _mapCtrl = if (!isNull _disp) then { _disp displayCtrl 51 } else { controlNull };
        _mOpen = !isNull _mapCtrl && {ctrlShown _mapCtrl};
        if (_mOpen) then {
            private _w2 = _mapCtrl ctrlMapScreenToWorld getMousePosition;
            private _wx = _w2 param [0, 0];
            private _wy = _w2 param [1, 0];
            _cAsl = [_wx, _wy, getTerrainHeightASL [_wx, _wy]];
        } else {
            _cAsl = AGLToASL (screenToWorld getMousePosition);
        };
    };
    private _cx0 = _cAsl select 0;
    private _cy0 = _cAsl select 1;
    private _nrm0 = surfaceNormal [_cx0, _cy0];
    _cursorBundle = createHashMapFromArray [
        ["pos_xy_asl", [
            (round (_cx0 * 100)) / 100,
            (round (_cy0 * 100)) / 100,
            (round ((_cAsl select 2) * 100)) / 100
        ]],
        ["slope_deg", (round ((acos ((_nrm0 param [2, 1]) max -1 min 1)) * 10)) / 10],
        ["surface_type", surfaceType [_cx0, _cy0]],
        ["map_open", _mOpen]
    ];
};

private _posAsl = _cursorBundle getOrDefault ["pos_xy_asl", [0, 0, 0]];
private _cx = _posAsl select 0;
private _cy = _posAsl select 1;

private _cursorCtx = createHashMapFromArray [
    ["pos_xy_asl", _posAsl],
    ["slope_deg", _cursorBundle getOrDefault ["slope_deg", 0]],
    ["surface_type", _cursorBundle getOrDefault ["surface_type", ""]],
    ["map_open", _cursorBundle getOrDefault ["map_open", false]]
];

// Sample immediate 50m local cover around the cursor point.
private _nearHouses = nearestTerrainObjects [[_cx, _cy, 0], ["HOUSE", "BUILDING"], 50, false, true];
private _enterableSum = 0;
{
    _enterableSum = _enterableSum + (count (_x buildingPos -1));
} forEach _nearHouses;

private _nearTrees = count (nearestTerrainObjects [[_cx, _cy, 0], ["TREE", "SMALL TREE"], 50, false, true]);
private _nearWalls = count (nearestTerrainObjects [[_cx, _cy, 0], ["WALL", "FENCE", "ROCK", "ROCKS"], 50, false, true]);

private _cover50 = createHashMapFromArray [
    ["buildings", count _nearHouses],
    ["enterable_positions", _enterableSum],
    ["trees", _nearTrees],
    ["walls_rocks", _nearWalls]
];

// Refresh live context first so any AI agent receiving the event also sees fresh selection & camera.
private _liveCtx = [false] call FUNC(pushContext);

private _ev = createHashMapFromArray [
    ["seq", 0],
    ["tick_time", (round (diag_tickTime * 100)) / 100],
    ["world_name", worldName],
    ["mission_name", missionName],
    ["prompt", _trimmed],
    ["preset_kind", _presetKind],
    ["target_chat", _targetChat],
    ["cursor", _cursorCtx],
    ["local_cover_50m", _cover50],
    ["selected_counts", _liveCtx getOrDefault ["selected_counts", createHashMap]]
];

private _hov = _cursorBundle get "hovered_entity";
if (!isNil "_hov" && {_hov isEqualType createHashMap}) then {
    _ev set ["hovered_entity", _hov];
};

private _fZone = uiNamespace getVariable QGVAR(focusZone);
if (!isNil "_fZone" && {_fZone isEqualType createHashMap}) then {
    _ev set ["focus_zone", _fZone];
};

private _losP = uiNamespace getVariable QGVAR(losProbe);
if (!isNil "_losP" && {_losP isEqualType createHashMap}) then {
    _ev set ["active_los_probe", _losP];
};

private _vsP = uiNamespace getVariable QGVAR(viewshedProbe);
if (!isNil "_vsP" && {_vsP isEqualType createHashMap}) then {
    _ev set ["active_viewshed_probe", _vsP];
};

(["ai_bridge.push_event", createHashMapFromArray [["event", _ev]]] call EFUNC(main,callExtension)) params ["_ok", "_res"];
if (_ok && {_res isEqualType createHashMap}) then {
    private _seq = _res getOrDefault ["seq", 1];
    private _msg = format [localize LSTRING(Msg_Sent), _seq, round _cx, round _cy];
    systemChat _msg;
    if (is3DEN) then {
        ["3DENNotification", [_msg, 0]] call BIS_fnc_3DENNotification;
    };
};
