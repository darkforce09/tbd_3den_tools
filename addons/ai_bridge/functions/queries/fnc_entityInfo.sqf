#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_entityInfo.sqf
    Author: Darkforce
    Description:
        Resolves a 3DEN entity id (object, group leader, or marker) to its class
        name and ASL position.
    Parameter(s):
        _params (HashMap): {id: Number}
    Returns:
        HashMap: {class_name: String, pos_xy_asl: [x, y, z]}
*/

params [["_params", createHashMap, [createHashMap]]];

private _id = round (_params getOrDefault ["id", -1]);
private _ent = get3DENEntity _id;
private _cls = "";
private _posAsl = [0, 0, 0];

if (_ent isEqualType objNull && {!isNull _ent}) then {
    _cls = typeOf _ent;
    _posAsl = getPosASL _ent;
} else {
    if (_ent isEqualType grpNull && {!isNull _ent}) then {
        private _ldr = leader _ent;
        if (!isNull _ldr) then {
            _cls = typeOf _ldr;
            _posAsl = getPosASL _ldr;
        };
    } else {
        if (_ent isEqualType "" && {_ent != ""}) then {
            _cls = markerType _ent;
            private _mp = getMarkerPos _ent;
            _posAsl = [_mp select 0, _mp select 1, getTerrainHeightASL [_mp select 0, _mp select 1]];
        };
    };
};

createHashMapFromArray [
    ["class_name", _cls],
    ["pos_xy_asl", [
        (round ((_posAsl select 0) * 100)) / 100,
        (round ((_posAsl select 1) * 100)) / 100,
        (round ((_posAsl select 2) * 100)) / 100
    ]]
]
