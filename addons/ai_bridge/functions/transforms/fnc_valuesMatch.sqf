#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_valuesMatch.sqf
    Author: Darkforce
    Description:
        Compares a read-back value with a written one; numbers match within
        1e-4, everything else must be equal.
    Parameter(s):
        _actual (Any): Value read back
        _wanted (Any): Value written
    Returns:
        Boolean: true when the values match
*/

params ["_actual", "_wanted"];

if (isNil "_actual" || {isNil "_wanted"}) exitWith { false };
if (_actual isEqualType 0 && {_wanted isEqualType 0}) exitWith {
    abs (_actual - _wanted) < 1e-4
};
_actual isEqualTo _wanted
