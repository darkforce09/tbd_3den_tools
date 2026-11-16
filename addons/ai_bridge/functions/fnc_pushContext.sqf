#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_pushContext.sqf
    Author: Darkforce
    Description:
        Builds a complete EditorContextSnapshot (3D camera, 2D map viewport,
        selected entities, explicit/implicit focus zone, and active interactive
        sightline & viewshed probes) and pushes it to ai_bridge.push_context.
    Parameter(s):
        _returnOnly (Boolean): Unused flag reserved for direct RPC calls (always pushes & returns)
    Returns:
        HashMap: EditorContextSnapshot structure
*/

params [["_returnOnly", false, [false]]];
private _unused = _returnOnly;
_unused = nil;

disableSerialization;
private _disp = findDisplay 313;
private _mapCtrl = if (!isNull _disp) then { _disp displayCtrl 51 } else { controlNull };
private _mapOpen = !isNull _mapCtrl && {ctrlShown _mapCtrl};

// 1. Camera & 2D Map telemetry.
private _camPosAgl = positionCameraToWorld [0, 0, 0];
private _camAheadAgl = positionCameraToWorld [0, 0, 1];
private _camPosAsl = AGLToASL _camPosAgl;
private _camDir = _camPosAgl vectorFromTo _camAheadAgl;
private _lookAgl = screenToWorld [0.5, 0.5];
private _lookAsl = AGLToASL _lookAgl;

private _mapCenterAsl = _lookAsl;
if (!isNull _mapCtrl) then {
    private _mc = _mapCtrl ctrlMapScreenToWorld [0.5, 0.5];
    private _mcx = _mc param [0, _lookAsl select 0];
    private _mcy = _mc param [1, _lookAsl select 1];
    _mapCenterAsl = [_mcx, _mcy, getTerrainHeightASL [_mcx, _mcy]];
};

private _cameraSnap = createHashMapFromArray [
    ["pos_xy_asl", [
        (round ((_camPosAsl select 0) * 100)) / 100,
        (round ((_camPosAsl select 1) * 100)) / 100,
        (round ((_camPosAsl select 2) * 100)) / 100
    ]],
    ["alt_atl_m", (round ((_camPosAgl select 2) * 100)) / 100],
    ["dir_vec", [
        (round ((_camDir select 0) * 1000)) / 1000,
        (round ((_camDir select 1) * 1000)) / 1000,
        (round ((_camDir select 2) * 1000)) / 1000
    ]],
    ["look_target_xy_asl", [
        (round ((_lookAsl select 0) * 100)) / 100,
        (round ((_lookAsl select 1) * 100)) / 100,
        (round ((_lookAsl select 2) * 100)) / 100
    ]],
    ["map_center_xy_asl", [
        (round ((_mapCenterAsl select 0) * 100)) / 100,
        (round ((_mapCenterAsl select 1) * 100)) / 100,
        (round ((_mapCenterAsl select 2) * 100)) / 100
    ]],
    ["map_open", _mapOpen]
];

// 2. Selected 3DEN entities.
private _fnc_sideStr = {
    params ["_s"];
    switch (_s) do {
        case west: { "WEST" };
        case east: { "EAST" };
        case independent: { "GUER" };
        case civilian: { "CIV" };
        default { "EMPTY" };
    }
};

private _selRawObjs = if (is3DEN) then { get3DENSelected "object" } else { [] };
private _selRawGrps = if (is3DEN) then { get3DENSelected "group" } else { [] };
private _selRawTrgs = if (is3DEN) then { get3DENSelected "trigger" } else { [] };
private _selRawMrks = if (is3DEN) then { get3DENSelected "marker" } else { [] };

private _selObjs = [];
{
    if (!isNull _x) then {
        private _pAsl = getPosASL _x;
        private _pAtl = getPosATL _x;
        _selObjs pushBack (createHashMapFromArray [
            ["id", get3DENEntityID _x],
            ["class_name", typeOf _x],
            ["name", (_x get3DENAttribute "Name") param [0, ""]],
            ["description", (_x get3DENAttribute "description") param [0, ""]],
            ["side", [side _x] call _fnc_sideStr],
            ["pos_xy_asl", [
                (round ((_pAsl select 0) * 100)) / 100,
                (round ((_pAsl select 1) * 100)) / 100,
                (round ((_pAsl select 2) * 100)) / 100
            ]],
            ["pos_atl_z", (round ((_pAtl select 2) * 100)) / 100],
            ["dir_deg", (round ((getDir _x) * 10)) / 10]
        ]);
    };
} forEach (_selRawObjs select [0, 64]);

private _selGrps = [];
{
    if (!isNull _x) then {
        private _ldr = leader _x;
        private _lp = if (!isNull _ldr) then { getPosASL _ldr } else { [0, 0, 0] };
        _selGrps pushBack (createHashMapFromArray [
            ["id", get3DENEntityID _x],
            ["group_id", groupId _x],
            ["side", [side _x] call _fnc_sideStr],
            ["unit_count", count (units _x)],
            ["leader_pos_xy_asl", [
                (round ((_lp select 0) * 100)) / 100,
                (round ((_lp select 1) * 100)) / 100,
                (round ((_lp select 2) * 100)) / 100
            ]]
        ]);
    };
} forEach (_selRawGrps select [0, 32]);

private _selTrgs = [];
{
    if (!isNull _x) then {
        private _tp = getPosASL _x;
        private _area = triggerArea _x;
        _selTrgs pushBack (createHashMapFromArray [
            ["id", get3DENEntityID _x],
            ["name", (_x get3DENAttribute "Name") param [0, ""]],
            ["text", triggerText _x],
            ["center_xy_asl", [
                (round ((_tp select 0) * 100)) / 100,
                (round ((_tp select 1) * 100)) / 100,
                (round ((_tp select 2) * 100)) / 100
            ]],
            ["half_width_m", _area param [0, 50]],
            ["half_height_m", _area param [1, 50]],
            ["is_rectangle", _area param [3, true]],
            ["angle_deg", _area param [2, 0]]
        ]);
    };
} forEach (_selRawTrgs select [0, 16]);

private _selMrks = [];
{
    if (_x isEqualType "" && {_x != ""}) then {
        private _mp = getMarkerPos _x;
        private _ms = getMarkerSize _x;
        _selMrks pushBack (createHashMapFromArray [
            ["id", get3DENEntityID _x],
            ["marker_name", _x],
            ["text", markerText _x],
            ["shape", markerShape _x],
            ["marker_type", markerType _x],
            ["color", markerColor _x],
            ["pos_xy_asl", [
                (round ((_mp select 0) * 100)) / 100,
                (round ((_mp select 1) * 100)) / 100,
                (round ((getTerrainHeightASL [_mp select 0, _mp select 1]) * 100)) / 100
            ]],
            ["size_ab", [_ms param [0, 1], _ms param [1, 1]]],
            ["angle_deg", markerDir _x]
        ]);
    };
} forEach (_selRawMrks select [0, 32]);

private _selCounts = createHashMapFromArray [
    ["objects", count _selRawObjs],
    ["groups", count _selRawGrps],
    ["triggers", count _selRawTrgs],
    ["markers", count _selRawMrks]
];

private _selEntities = createHashMapFromArray [
    ["objects", _selObjs],
    ["groups", _selGrps],
    ["triggers", _selTrgs],
    ["markers", _selMrks]
];

// 3. Explicit FocusZone & Implicit EffectiveZone fallback.
private _focusZone = uiNamespace getVariable QGVAR(focusZone);
private _effectiveZone = _focusZone;

if (isNil "_effectiveZone" || {!(_effectiveZone isEqualType createHashMap)}) then {
    if (_selTrgs isNotEqualTo []) then {
        private _t0 = _selTrgs select 0;
        _effectiveZone = createHashMapFromArray [
            ["label", _t0 getOrDefault ["name", "Selected Trigger"]],
            ["source", "selected_trigger"],
            ["shape", ["ellipse", "rectangle"] select (_t0 getOrDefault ["is_rectangle", true])],
            ["center_xy_asl", _t0 get "center_xy_asl"],
            ["width_m", (_t0 getOrDefault ["half_width_m", 50]) * 2],
            ["height_m", (_t0 getOrDefault ["half_height_m", 50]) * 2],
            ["angle_deg", _t0 getOrDefault ["angle_deg", 0]]
        ];
    } else {
        private _areaMrks = _selMrks select { (_x getOrDefault ["shape", ""]) in ["RECTANGLE", "ELLIPSE"] };
        if (_areaMrks isNotEqualTo []) then {
            private _m0 = _areaMrks select 0;
            private _ab = _m0 getOrDefault ["size_ab", [100, 100]];
            _effectiveZone = createHashMapFromArray [
                ["label", _m0 getOrDefault ["marker_name", "Selected Marker"]],
                ["source", "selected_marker"],
                ["shape", toLowerANSI (_m0 getOrDefault ["shape", "rectangle"])],
                ["center_xy_asl", _m0 get "pos_xy_asl"],
                ["width_m", (_ab select 0) * 2],
                ["height_m", (_ab select 1) * 2],
                ["angle_deg", _m0 getOrDefault ["angle_deg", 0]]
            ];
        } else {
            if (count _selObjs >= 2) then {
                private _minX = 1e9;
                private _maxX = -1e9;
                private _minY = 1e9;
                private _maxY = -1e9;
                {
                    private _op = _x get "pos_xy_asl";
                    private _ox = _op select 0;
                    private _oy = _op select 1;
                    if (_ox < _minX) then { _minX = _ox; };
                    if (_ox > _maxX) then { _maxX = _ox; };
                    if (_oy < _minY) then { _minY = _oy; };
                    if (_oy > _maxY) then { _maxY = _oy; };
                } forEach _selObjs;
                private _bcx = 0.5 * (_minX + _maxX);
                private _bcy = 0.5 * (_minY + _maxY);
                _effectiveZone = createHashMapFromArray [
                    ["label", "Selection BBox"],
                    ["source", "selection_bbox"],
                    ["shape", "rectangle"],
                    ["center_xy_asl", [_bcx, _bcy, getTerrainHeightASL [_bcx, _bcy]]],
                    ["width_m", ((_maxX - _minX) + 60) max 100],
                    ["height_m", ((_maxY - _minY) + 60) max 100],
                    ["angle_deg", 0]
                ];
            };
        };
    };
};

private _ctx = createHashMapFromArray [
    ["is_3den", is3DEN],
    ["is_preview", is3DENPreview],
    ["world_name", worldName],
    ["world_size_m", worldSize],
    ["mission_name", missionName],
    ["tick_time", (round (diag_tickTime * 100)) / 100],
    ["camera", _cameraSnap],
    ["selected_counts", _selCounts],
    ["selected", _selEntities]
];

if (!isNil "_focusZone" && {_focusZone isEqualType createHashMap}) then {
    _ctx set ["focus_zone", _focusZone];
};
if (!isNil "_effectiveZone" && {_effectiveZone isEqualType createHashMap}) then {
    _ctx set ["effective_zone", _effectiveZone];
};

private _losProbe = uiNamespace getVariable QGVAR(losProbe);
if (!isNil "_losProbe" && {_losProbe isEqualType createHashMap}) then {
    _ctx set ["active_los_probe", _losProbe];
};

private _vsProbe = uiNamespace getVariable QGVAR(viewshedProbe);
if (!isNil "_vsProbe" && {_vsProbe isEqualType createHashMap}) then {
    _ctx set ["active_viewshed_probe", _vsProbe];
};

["ai_bridge.push_context", createHashMapFromArray [["context", _ctx]]] call EFUNC(main,callExtension);

_ctx
