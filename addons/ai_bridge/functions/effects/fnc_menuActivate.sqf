#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_menuActivate.sqf
    Author: Darkforce
    Description:
        RPC menu_activate: presses a control (by class name or IDC) on the
        given display or the top display with ctrlActivate after checking it
        exists and is enabled. With click, it only focuses the control and
        returns its centre as window-client fractions so the caller can press
        it with a real mouse click (engine buttons such as Direct Connect
        ignore ctrlActivate).
    Parameter(s):
        _params (HashMap): {idd?, idc?, class_name?, click?}
    Returns:
        HashMap: {ok, status, message, x_frac?, y_frac?}
*/

disableSerialization;
params [["_params", createHashMap, [createHashMap]]];

private _idd = _params getOrDefault ["idd", -1];
private _display = if (_idd >= 0) then { findDisplay _idd } else { (call FUNC(topDisplay)) select 1 };
if (isNull _display) exitWith {
    createHashMapFromArray [["ok", false], ["status", "no_display"], ["message", format ["Display #%1 is not open", _idd]]]
};

private _className = _params getOrDefault ["class_name", ""];
private _ctrl = [_display, _params getOrDefault ["idc", -1], _className] call FUNC(findControl);
if (isNull _ctrl) exitWith {
    createHashMapFromArray [
        ["ok", false], ["status", "not_found"],
        ["message", format ["No control '%1' (IDC %2) on display #%3", _className, _params getOrDefault ["idc", -1], ctrlIDD _display]]
    ]
};
if (!ctrlEnabled _ctrl) exitWith {
    createHashMapFromArray [["ok", false], ["status", "disabled"], ["message", format ["'%1' is disabled", ctrlClassName _ctrl]]]
};

if (_params getOrDefault ["click", false]) exitWith {
    // ctrlPosition is relative to the parent controls group; add every parent's origin.
    (ctrlPosition _ctrl) params ["_x", "_y", "_w", "_h"];
    private _parent = ctrlParentControlsGroup _ctrl;
    while {!isNull _parent} do {
        (ctrlPosition _parent) params ["_px", "_py"];
        _x = _x + _px;
        _y = _y + _py;
        _parent = ctrlParentControlsGroup _parent;
    };
    ctrlSetFocus _ctrl;
    createHashMapFromArray [
        ["ok", true], ["status", "click_point"],
        ["message", format ["Clicking '%1' (IDC %2) on display #%3", ctrlClassName _ctrl, ctrlIDC _ctrl, ctrlIDD _display]],
        ["x_frac", (((_x + _w / 2) - safeZoneX) / safeZoneW) max 0 min 1],
        ["y_frac", (((_y + _h / 2) - safeZoneY) / safeZoneH) max 0 min 1]
    ]
};

// Button scripts run synchronously and may overwrite non-private caller locals.
private _tbdMessage = format ["Activated '%1' (IDC %2) on display #%3", ctrlClassName _ctrl, ctrlIDC _ctrl, ctrlIDD _display];
ctrlActivate _ctrl;
createHashMapFromArray [["ok", true], ["status", "activated"], ["message", _tbdMessage]]
