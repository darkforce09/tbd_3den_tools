#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_attributesGet.sqf
    Author: Darkforce
    Description:
        RPC attributes_get: reads attribute values by property key from the
        mission section or from the given/selected entities of a type.
    Parameter(s):
        _params (HashMap): AttributesGetRequest DTO
    Returns:
        HashMap: AttributesGetResponse
*/

params [["_params", createHashMap, [createHashMap]]];

private _scope = _params getOrDefault ["scope", ""];
private _properties = _params getOrDefault ["properties", []];
private _isMission = isClass (configFile >> "Cfg3DEN" >> "Mission" >> _scope);
private _values = [];

private _targets = if (_isMission) then { [_scope] } else { [_scope, _params getOrDefault ["entity_ids", []]] call FUNC(resolveAttributeTargets) };
{
    private _target = _x;
    {
        private _read = [_target, _x, _isMission] call FUNC(readAttributeValue);
        private _entry = createHashMapFromArray [["property", _x], ["value", _read param [0, nil]]];
        if (!_isMission) then { _entry set ["entity_id", get3DENEntityID _target]; };
        _values pushBack _entry;
    } forEach _properties;
} forEach _targets;

createHashMapFromArray [["values", _values]]
