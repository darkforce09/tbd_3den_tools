#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_menuFillDialog.sqf
    Author: Darkforce
    Description:
        RPC menu_fill_dialog: writes text into edit boxes of a dialog by
        control class. Used for the direct-connect address/port and server
        password prompts; their engine OK buttons ignore ctrlActivate, so the
        caller confirms with a real click.
    Parameter(s):
        _params (HashMap): {idd, fields: [{class_name, text}]}
    Returns:
        HashMap: {ok, status, message}
*/

disableSerialization;
params [["_params", createHashMap, [createHashMap]]];

private _idd = _params getOrDefault ["idd", -1];
private _display = findDisplay _idd;
if (isNull _display) exitWith {
    createHashMapFromArray [["ok", false], ["status", "no_display"], ["message", format ["Display #%1 is not open", _idd]]]
};

private _missing = [];
{
    private _class = _x getOrDefault ["class_name", ""];
    private _ctrl = [_display, -1, _class] call FUNC(findControl);
    if (isNull _ctrl) then {
        _missing pushBack _class;
    } else {
        _ctrl ctrlSetText (_x getOrDefault ["text", ""]);
    };
} forEach (_params getOrDefault ["fields", []]);

if (_missing isNotEqualTo []) exitWith {
    createHashMapFromArray [["ok", false], ["status", "not_found"], ["message", format ["Missing controls on display #%1: %2", _idd, _missing]]]
};

createHashMapFromArray [["ok", true], ["status", "filled"], ["message", format ["Filled display #%1", _idd]]]
