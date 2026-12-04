#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_collectZoneEntities.sqf
    Author: Darkforce
    Description:
        Collects placed 3DEN mission objects (up to 200), groups (up to 100,
        by leader position), and markers (up to 100) inside a zone.
    Parameter(s):
        _zone (HashMap): FocusZone structure
    Returns:
        HashMap: {mission_objects, mission_groups, mission_markers}
*/

params [["_zone", createHashMap, [createHashMap]]];

private _allEnts = if (is3DEN) then { all3DENEntities } else { [[], [], [], [], [], []] };
private _missionObjs = [];
{
    if (!isNull _x && {count _missionObjs < 200}) then {
        private _pAsl = getPosASL _x;
        if (([_zone, [_pAsl]] call FUNC(zoneContainsPoints)) select 0) then {
            private _pAtl = getPosATL _x;
            _missionObjs pushBack (createHashMapFromArray [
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
    };
} forEach (_allEnts param [0, []]);

private _missionGrps = [];
{
    if (!isNull _x && {count _missionGrps < 100}) then {
        private _ldr = leader _x;
        if (!isNull _ldr) then {
            private _lp = getPosASL _ldr;
            if (([_zone, [_lp]] call FUNC(zoneContainsPoints)) select 0) then {
                _missionGrps pushBack (createHashMapFromArray [
                    ["id", get3DENEntityID _x],
                    ["group_id", groupId _x],
                    ["side", [side _x] call FUNC(sideToString)],
                    ["unit_count", count (units _x)],
                    ["leader_pos_xy_asl", (_lp apply { ROUND_TO(_x,100) })]
                ]);
            };
        };
    };
} forEach (_allEnts param [1, []]);

private _missionMrks = [];
{
    if (_x isEqualType "" && {_x != ""} && {count _missionMrks < 100}) then {
        private _mp = getMarkerPos _x;
        if (([_zone, [_mp]] call FUNC(zoneContainsPoints)) select 0) then {
            private _ms = getMarkerSize _x;
            _missionMrks pushBack (createHashMapFromArray [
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
    };
} forEach (_allEnts param [5, []]);

createHashMapFromArray [
    ["mission_objects", _missionObjs],
    ["mission_groups", _missionGrps],
    ["mission_markers", _missionMrks]
]
