#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_opDeleteEntities.sqf
    Author: Darkforce
    Description:
        apply_ops operation delete_entities: deletes the 3DEN entities with the given ids.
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

private _ids = _opMap getOrDefault ["ids", []];
private _toDel = [];
{
    private _ent = get3DENEntity (round _x);
    if ((_ent isNotEqualTo -1) && {_ent isNotEqualTo objNull} && {_ent isNotEqualTo grpNull} && {_ent isNotEqualTo ""}) then {
        _toDel pushBack _ent;
    };
} forEach _ids;
if (_toDel isNotEqualTo []) then {
    delete3DENEntities _toDel;
};
_res set ["ok", true];
_res set ["count", count _toDel];
