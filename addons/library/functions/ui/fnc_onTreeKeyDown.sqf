#include "\z\tbd_3den_tools\addons\library\script_component.hpp"
/*
    File: fnc_onTreeKeyDown.sqf
    Author: Darkforce
    Description:
        Handles keyboard shortcuts on the composition tree (Delete key = 211).
    Parameter(s):
        _ctrl (Control): Tree control
        _key  (Number):  DIK key code
    Returns:
        Boolean: True if key event was consumed
*/

params ["_ctrl", "_key"];

if (_key == 211) exitWith {
    [ctrlParent _ctrl] call FUNC(deleteSelection);
    true
};

false
