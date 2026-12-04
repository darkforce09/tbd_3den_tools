#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_opMoveEntity.sqf
    Author: Darkforce
    Description:
        apply_ops operation move_entity: moves (and optionally rotates) an object or marker entity.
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

private _id = round (_opMap getOrDefault ["id", -1]);
private _xy = _opMap getOrDefault ["xy", [0, 0]];
private _zAgl = _opMap getOrDefault ["z_agl_m", 0];
private _dirOpt = _opMap get "dir_deg";
private _rotation = _opMap getOrDefault ["rotation", []];
if (isNil "_rotation") then { _rotation = []; };
if (_rotation isEqualTo [] && {!isNil "_dirOpt"}) then {
    _rotation = [0, 0, _dirOpt];
};
private _snap = _opMap getOrDefault ["snap_to_terrain", false];

private _ent = get3DENEntity _id;
private _px = _xy param [0, 0];
private _py = _xy param [1, 0];

if (_ent isEqualType objNull && {!isNull _ent}) then {
    [_ent, [_px, _py], _zAgl, _rotation, _snap] call FUNC(setEntityTransform);
    _res set ["ok", true];
    _res set ["id", _id];
} else {
    if (_ent isEqualType "" && {_ent != ""}) then {
        _ent set3DENAttribute ["position", [_px, _py, 0]];
        if (_rotation isNotEqualTo []) then {
            _ent set3DENAttribute ["rotation", _rotation select 2];
        };
        _res set ["ok", true];
        _res set ["id", _id];
    } else {
        _res set ["error", format ["Entity ID %1 not found", _id]];
    };
};
