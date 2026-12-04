#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_findControl.sqf
    Author: Darkforce
    Description:
        Finds a control of a display by config class name (preferring a
        shown one) or, when no class is given, by IDC.
    Parameter(s):
        _display (Display): Display to search
        _idc (Number): Control IDC (used when _className is "")
        _className (String): Control config class name
    Returns:
        Control: Matching control, or controlNull
*/

disableSerialization;
params [["_display", displayNull, [displayNull]], ["_idc", -1, [0]], ["_className", "", [""]]];

if (_className == "") exitWith {
    _display displayCtrl _idc
};

private _matches = (allControls _display) select {ctrlClassName _x == _className};
private _shownIdx = _matches findIf {ctrlShown _x};
if (_shownIdx >= 0) exitWith {
    _matches select _shownIdx
};
_matches param [0, controlNull]
