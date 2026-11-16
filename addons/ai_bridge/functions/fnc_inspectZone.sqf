#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_inspectZone.sqf
    Author: Darkforce
    Description:
        Performs a detailed live 3DEN inspection of a rectangular, elliptical,
        or polygonal FocusZone: samples terrain elevations & slopes, surface
        breakdown, trees, walls/rocks, enterable building footprints
        (buildingPos counts), road exits, and placed 3DEN mission entities.
    Parameter(s):
        _params (HashMap): {zone: FocusZone, grid_steps: Number}
    Returns:
        HashMap: InspectZoneResponse structure
*/

params [["_params", createHashMap, [createHashMap]]];

private _zone = _params get "zone";
if (isNil "_zone" || {!(_zone isEqualType createHashMap)}) then {
    _zone = [[], 200, 200, 0, [], false, "rpc"] call FUNC(setFocusZone);
};

private _steps = (_params getOrDefault ["grid_steps", 17]) max 5 min 41;
private _shape = _zone getOrDefault ["shape", "rectangle"];
private _cAsl = _zone getOrDefault ["center_xy_asl", [0, 0, 0]];
private _cx = _cAsl select 0;
private _cy = _cAsl select 1;
private _hw = ((_zone getOrDefault ["width_m", 400]) * 0.5) max 5.0;
private _hh = ((_zone getOrDefault ["height_m", 400]) * 0.5) max 5.0;
private _ang = _zone getOrDefault ["angle_deg", 0];
private _poly = _zone getOrDefault ["polygon_xy", []];

private _cosA = cos _ang;
private _sinA = sin _ang;

private _fnc_inZone = {
    params ["_px", "_py"];
    if (_shape == "polygon" && {count _poly >= 3}) exitWith {
        [_px, _py, 0] inPolygon (_poly apply { [_x select 0, _x select 1, 0] })
    };
    private _dx = _px - _cx;
    private _dy = _py - _cy;
    private _lx = (_dx * _cosA) - (_dy * _sinA);
    private _ly = (_dx * _sinA) + (_dy * _cosA);
    if (_shape == "ellipse") then {
        (((_lx / _hw) ^ 2) + ((_ly / _hh) ^ 2)) <= 1.0
    } else {
        (abs _lx <= _hw) && {abs _ly <= _hh}
    }
};

// 1. Sample elevation grid, slope distribution, and surface breakdown.
private _minZ = 1e9;
private _maxZ = -1e9;
private _sumSlope = 0;
private _maxSlope = 0;
private _sampleCnt = 0;
private _surfCounts = createHashMap;
private _elevRows = [];

for "_iy" from 0 to (_steps - 1) do {
    private _sy = (_cy - _hh) + (_iy / (_steps - 1)) * (2.0 * _hh);
    private _row = [];
    for "_ix" from 0 to (_steps - 1) do {
        private _sx = (_cx - _hw) + (_ix / (_steps - 1)) * (2.0 * _hw);
        private _z = getTerrainHeightASL [_sx, _sy];
        _row pushBack ((round (_z * 100)) / 100);

        if ([_sx, _sy] call _fnc_inZone) then {
            if (_z < _minZ) then { _minZ = _z; };
            if (_z > _maxZ) then { _maxZ = _z; };
            private _nrm = surfaceNormal [_sx, _sy];
            private _slp = acos ((_nrm param [2, 1]) max -1 min 1);
            _sumSlope = _sumSlope + _slp;
            if (_slp > _maxSlope) then { _maxSlope = _slp; };
            _sampleCnt = _sampleCnt + 1;

            private _sType = if (surfaceIsWater [_sx, _sy]) then { "water" } else { surfaceType [_sx, _sy] };
            _surfCounts set [_sType, (_surfCounts getOrDefault [_sType, 0]) + 1];
        };
    };
    _elevRows pushBack _row;
};

if (_sampleCnt == 0) then {
    _minZ = getTerrainHeightASL [_cx, _cy];
    _maxZ = _minZ;
    _sampleCnt = 1;
};

private _surfPct = createHashMap;
{
    _surfPct set [_x, (round (((_y / _sampleCnt) * 100) * 10)) / 10];
} forEach _surfCounts;

// 2. Buildings, trees, walls/rocks, and roads inside the zone.
private _searchRad = sqrt ((_hw ^ 2) + (_hh ^ 2));
private _buildings = [];
private _totalBpos = 0;
{
    private _p = getPosASL _x;
    if ([_p select 0, _p select 1] call _fnc_inZone) then {
        private _bCnt = count (_x buildingPos -1);
        _totalBpos = _totalBpos + _bCnt;
        if (count _buildings < 180) then {
            private _bb = 0 boundingBoxReal _x;
            _bb params ["_bMin", "_bMax"];
            private _dx = abs ((_bMax select 0) - (_bMin select 0));
            private _dy = abs ((_bMax select 1) - (_bMin select 1));
            private _dz = abs ((_bMax select 2) - (_bMin select 2));
            private _cls = typeOf _x;
            private _mName = (getModelInfo _x) param [0, ""];
            _buildings pushBack (createHashMapFromArray [
                ["class_name", [_mName, _cls] select (_cls != "")],
                ["model", _mName],
                ["pos_xy_asl", [
                    (round ((_p select 0) * 100)) / 100,
                    (round ((_p select 1) * 100)) / 100,
                    (round ((_p select 2) * 100)) / 100
                ]],
                ["dir_deg", (round ((getDir _x) * 10)) / 10],
                ["dims_xyz_m", [
                    (round (_dx * 100)) / 100,
                    (round (_dy * 100)) / 100,
                    (round (_dz * 100)) / 100
                ]],
                ["enterable_positions", _bCnt]
            ]);
        };
    };
} forEach (nearestTerrainObjects [[_cx, _cy, 0], ["HOUSE", "BUILDING"], _searchRad, false, true]);

private _treeCount = {
    private _p = getPosASL _x;
    [_p select 0, _p select 1] call _fnc_inZone
} count (nearestTerrainObjects [[_cx, _cy, 0], ["TREE", "SMALL TREE"], _searchRad, false, true]);

private _wallRockCount = {
    private _p = getPosASL _x;
    [_p select 0, _p select 1] call _fnc_inZone
} count (nearestTerrainObjects [[_cx, _cy, 0], ["WALL", "FENCE", "ROCK", "ROCKS"], _searchRad, false, true]);

private _roads = [];
{
    (getRoadInfo _x) params [
        ["_mapType", "", [""]],
        ["_rWidth", 6, [0]],
        ["_isPed", false, [false]],
        "",
        "",
        "",
        ["_begPos", [0, 0, 0], [[]]],
        ["_endPos", [0, 0, 0], [[]]],
        ["_isBridge", false, [false]]
    ];
    if (!_isPed || {_isBridge}) then {
        private _mx = 0.5 * ((_begPos select 0) + (_endPos select 0));
        private _my = 0.5 * ((_begPos select 1) + (_endPos select 1));
        if ([_mx, _my] call _fnc_inZone) then {
            _roads pushBack (createHashMapFromArray [
                ["road_type", [_mapType, "TRACK"] select (_mapType == "")],
                ["width_m", (round (_rWidth * 10)) / 10],
                ["is_bridge", _isBridge],
                ["beg_xy_asl", [
                    (round ((_begPos select 0) * 10)) / 10,
                    (round ((_begPos select 1) * 10)) / 10,
                    (round ((_begPos select 2) * 10)) / 10
                ]],
                ["end_xy_asl", [
                    (round ((_endPos select 0) * 10)) / 10,
                    (round ((_endPos select 1) * 10)) / 10,
                    (round ((_endPos select 2) * 10)) / 10
                ]]
            ]);
        };
    };
} forEach ([_cx, _cy, 0] nearRoads _searchRad);

// 3. Placed 3DEN mission entities inside the zone.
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

private _allEnts = if (is3DEN) then { all3DENEntities } else { [[], [], [], [], [], []] };
private _missionObjs = [];
{
    if (!isNull _x && {count _missionObjs < 200}) then {
        private _pAsl = getPosASL _x;
        if ([_pAsl select 0, _pAsl select 1] call _fnc_inZone) then {
            private _pAtl = getPosATL _x;
            _missionObjs pushBack (createHashMapFromArray [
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
    };
} forEach (_allEnts param [0, []]);

private _missionGrps = [];
{
    if (!isNull _x && {count _missionGrps < 100}) then {
        private _ldr = leader _x;
        if (!isNull _ldr) then {
            private _lp = getPosASL _ldr;
            if ([_lp select 0, _lp select 1] call _fnc_inZone) then {
                _missionGrps pushBack (createHashMapFromArray [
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
        };
    };
} forEach (_allEnts param [1, []]);

private _missionMrks = [];
{
    if (_x isEqualType "" && {_x != ""} && {count _missionMrks < 100}) then {
        private _mp = getMarkerPos _x;
        if ([_mp select 0, _mp select 1] call _fnc_inZone) then {
            private _ms = getMarkerSize _x;
            _missionMrks pushBack (createHashMapFromArray [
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
    };
} forEach (_allEnts param [5, []]);

createHashMapFromArray [
    ["zone", _zone],
    ["min_elev_asl_m", (round (_minZ * 100)) / 100],
    ["max_elev_asl_m", (round (_maxZ * 100)) / 100],
    ["relief_m", (round ((_maxZ - _minZ) * 100)) / 100],
    ["mean_slope_deg", (round ((_sumSlope / _sampleCnt) * 10)) / 10],
    ["max_slope_deg", (round (_maxSlope * 10)) / 10],
    ["surface_breakdown_pct", _surfPct],
    ["tree_count", _treeCount],
    ["wall_rock_count", _wallRockCount],
    ["total_building_positions", _totalBpos],
    ["elevation_grid_rows", _elevRows],
    ["buildings", _buildings],
    ["roads", _roads],
    ["mission_objects", _missionObjs],
    ["mission_groups", _missionGrps],
    ["mission_markers", _missionMrks]
]
