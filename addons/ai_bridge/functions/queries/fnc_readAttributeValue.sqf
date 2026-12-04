#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_readAttributeValue.sqf
    Author: Darkforce
    Description:
        Reads one attribute value of the mission (section scope) or of an
        entity, converting engine-only types (sides, objects, groups) to
        strings so the value serializes to JSON.
    Parameter(s):
        _target (Any): Mission section name (String) when _isMission, else a 3DEN entity
        _property (String): Attribute property key
        _isMission (Boolean): true for mission attributes
    Returns:
        Array: [] when the attribute does not exist on the target, else [value]
*/

params ["_target", ["_property", "", [""]], ["_isMission", false, [false]]];

private _found = if (_isMission) then {
    private _value = _target get3DENMissionAttribute _property;
    if (isNil "_value") then { [] } else { [_value] }
} else {
    _target get3DENAttribute _property
};
if (_found isEqualTo []) exitWith { [] };

private _value = _found select 0;
if (isNil "_value") exitWith { [] };
if !(_value isEqualTypeAny [0, "", true, []]) then {
    _value = str _value;
};
[_value]
