#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_collectSelection.sqf
    Author: Darkforce
    Description:
        Reads the current 3DEN selection (up to 64 objects, 32 groups, 16
        triggers, 32 markers) into plain summaries plus full selection counts.
    Parameter(s): None
    Returns:
        HashMap: {counts: {objects, groups, triggers, markers}, entities: {objects, groups, triggers, markers}}
*/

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
            ["side", [side _x] call FUNC(sideToString)],
            ["pos_xy_asl", (_pAsl apply { ROUND_TO(_x,100) })],
            ["pos_atl_z", ROUND_TO(_pAtl select 2,100)],
            ["dir_deg", ROUND_TO(getDir _x,10)]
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
            ["side", [side _x] call FUNC(sideToString)],
            ["unit_count", count (units _x)],
            ["leader_pos_xy_asl", (_lp apply { ROUND_TO(_x,100) })]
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
            ["center_xy_asl", (_tp apply { ROUND_TO(_x,100) })],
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
                ROUND_TO(_mp select 0,100),
                ROUND_TO(_mp select 1,100),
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

createHashMapFromArray [
    ["counts", _selCounts],
    ["entities", _selEntities]
]
