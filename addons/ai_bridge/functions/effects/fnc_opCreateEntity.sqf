#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_opCreateEntity.sqf
    Author: Darkforce
    Description:
        apply_ops operation create_entity: creates an Object/Logic/Marker/Trigger 3DEN entity with
        direction, optional surface alignment, name, layer, and CSO attributes.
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

private _mode = _opMap getOrDefault ["mode", "Object"];
private _cls = _opMap getOrDefault ["class_name", ""];
private _xy = _opMap getOrDefault ["xy", [0, 0]];
private _zAgl = _opMap getOrDefault ["z_agl_m", 0];
private _dir = _opMap getOrDefault ["dir_deg", 0];
private _isEmpty = _opMap getOrDefault ["is_empty", true];
private _alignSurf = _opMap getOrDefault ["align_to_surface", false];
private _varName = _opMap getOrDefault ["name", ""];
private _layerName = _opMap getOrDefault ["layer_name", ""];
private _csoFlags = _opMap get "cso";

private _px = _xy param [0, 0];
private _py = _xy param [1, 0];
private _pos3 = [_px, _py, _zAgl];

private _ent = if (_mode == "Object") then {
    create3DENEntity ["Object", _cls, _pos3, _isEmpty]
} else {
    create3DENEntity [_mode, _cls, _pos3]
};

private _createdOk = if (_mode == "Marker") then {
    (_ent isEqualType "") && {_ent != ""}
} else {
    (_ent isEqualType objNull) && {!isNull _ent}
};

if (_createdOk) then {
    if (_mode == "Marker") then {
        _ent set3DENAttribute ["rotation", _dir];
        if (_varName != "") then {
            _ent set3DENAttribute ["text", _varName];
        };
    } else {
        _ent setDir _dir;
        if (_alignSurf) then {
            private _up = surfaceNormal [_px, _py];
            private _fwd = [sin _dir, cos _dir, 0];
            private _right = _fwd vectorCrossProduct _up;
            private _realFwd = _up vectorCrossProduct _right;
            _ent setVectorDirAndUp [_realFwd, _up];
        };
        _ent set3DENAttribute ["position", getPosATL _ent];
        if (_varName != "") then {
            _ent set3DENAttribute ["Name", _varName];
        };
        if (_mode == "Object" && {!isNil "_csoFlags"} && {_csoFlags isEqualType createHashMap}) then {
            _ent set3DENAttribute ["CSObject", _csoFlags getOrDefault ["simple_object", false]];
            _ent set3DENAttribute ["CSO_Align", _csoFlags getOrDefault ["align_to_terrain", false]];
            _ent set3DENAttribute ["CSO_Super", _csoFlags getOrDefault ["super_simple", false]];
            _ent set3DENAttribute ["CSO_Local", _csoFlags getOrDefault ["create_locally", true]];
        };
    };

    if (_layerName != "") then {
        private _lid = [_layerName] call FUNC(getOrCreateLayer);
        if (_lid >= 0) then {
            _ent set3DENLayer _lid;
        };
    };

    _res set ["ok", true];
    _res set ["id", get3DENEntityID _ent];
} else {
    _res set ["error", format ["create3DENEntity failed for %1 '%2'", _mode, _cls]];
};
