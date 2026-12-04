#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_collectZoneFeatures.sqf
    Author: Darkforce
    Description:
        Collects terrain features inside a zone: enterable buildings (up to 180,
        with dimensions and buildingPos counts), tree and wall/rock counts, and
        vehicle-usable road segments.
    Parameter(s):
        _zone (HashMap): FocusZone structure
    Returns:
        HashMap: {buildings, total_building_positions, tree_count, wall_rock_count, roads}
*/

params [["_zone", createHashMap, [createHashMap]]];

private _cAsl = _zone getOrDefault ["center_xy_asl", [0, 0, 0]];
private _cx = _cAsl select 0;
private _cy = _cAsl select 1;
private _hw = ((_zone getOrDefault ["width_m", 400]) * 0.5) max 5.0;
private _hh = ((_zone getOrDefault ["height_m", 400]) * 0.5) max 5.0;
private _searchRad = sqrt ((_hw ^ 2) + (_hh ^ 2));
private _houses = nearestTerrainObjects [[_cx, _cy, 0], ["HOUSE", "BUILDING"], _searchRad, false, true];
private _houseMask = [_zone, _houses apply { getPosASL _x }] call FUNC(zoneContainsPoints);
private _buildings = [];
private _totalBpos = 0;
{
    private _p = getPosASL _x;
    if (_houseMask select _forEachIndex) then {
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
                ["pos_xy_asl", (_p apply { ROUND_TO(_x,100) })],
                ["dir_deg", ROUND_TO(getDir _x,10)],
                ["dims_xyz_m", [
                    ROUND_TO(_dx,100),
                    ROUND_TO(_dy,100),
                    ROUND_TO(_dz,100)
                ]],
                ["enterable_positions", _bCnt]
            ]);
        };
    };
} forEach _houses;

private _treeCount = { _x } count ([_zone, (nearestTerrainObjects [[_cx, _cy, 0], ["TREE", "SMALL TREE"], _searchRad, false, true]) apply { getPosASL _x }] call FUNC(zoneContainsPoints));

private _wallRockCount = { _x } count ([_zone, (nearestTerrainObjects [[_cx, _cy, 0], ["WALL", "FENCE", "ROCK", "ROCKS"], _searchRad, false, true]) apply { getPosASL _x }] call FUNC(zoneContainsPoints));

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
        if (([_zone, [[_mx, _my]]] call FUNC(zoneContainsPoints)) select 0) then {
            _roads pushBack (createHashMapFromArray [
                ["road_type", [_mapType, "TRACK"] select (_mapType == "")],
                ["width_m", ROUND_TO(_rWidth,10)],
                ["is_bridge", _isBridge],
                ["beg_xy_asl", (_begPos apply { ROUND_TO(_x,10) })],
                ["end_xy_asl", (_endPos apply { ROUND_TO(_x,10) })]
            ]);
        };
    };
} forEach ([_cx, _cy, 0] nearRoads _searchRad);

createHashMapFromArray [
    ["buildings", _buildings],
    ["total_building_positions", _totalBpos],
    ["tree_count", _treeCount],
    ["wall_rock_count", _wallRockCount],
    ["roads", _roads]
]
