#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_opAddWaypoint.sqf
    Author: Darkforce
    Description:
        apply_ops operation add_waypoint: adds a waypoint of the given type to a 3DEN group.
        Runs inside the caller's collect3DENHistory transaction.
    Parameter(s):
        _opMap (HashMap): Operation fields
        _res   (HashMap): Result record {op, ok}; filled in place (ok, id, count, error)
    Returns: None
*/

params [
    ["_opMap", createHashMap, [createHashMap]],
    ["_res", createHashMap, [createHashMap]]
];

private _gid = round (_opMap getOrDefault ["group_id", -1]);
private _xy = _opMap getOrDefault ["xy", [0, 0]];
private _wpType = _opMap getOrDefault ["waypoint_type", "Move"];

private _grp = get3DENEntity _gid;
if (_grp isEqualType grpNull && {!isNull _grp}) then {
    private _wp = _grp create3DENEntity ["Waypoint", _wpType, [_xy param [0, 0], _xy param [1, 0], 0]];
    _res set ["ok", true];
    _res set ["id", get3DENEntityID _wp];
} else {
    _res set ["error", format ["Group ID %1 not found", _gid]];
};
