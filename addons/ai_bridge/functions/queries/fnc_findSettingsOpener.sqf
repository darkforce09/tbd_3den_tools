#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_findSettingsOpener.sqf
    Author: Darkforce
    Description:
        Finds how to open the options display of a category from the current
        screen: already open; its engine button on the main menu, Options hub,
        or pause menu; the 3DEN Options action; or the pause menu's Options
        hub button (IDC 101) as a first step.
    Parameter(s):
        _category (String): Settings category
    Returns:
        Array: [how ("open", "button", "eden", "hub", or ""), display IDD, control or controlNull]
*/

disableSerialization;
params [["_category", "", [""]]];

([_category] call FUNC(settingsCategoryInfo)) params ["_class", "_openerIdc", "_edenAction"];
if (_class == "") exitWith { ["", -1, controlNull] };
private _idd = getNumber (configFile >> _class >> "idd");
if (!isNull (findDisplay _idd)) exitWith { ["open", _idd, controlNull] };

private _displays = allDisplays select {!isNull _x};
reverse _displays;
private _result = ["", _idd, controlNull];
{
    private _displayClass = [_x] call FUNC(resolveDisplayClass);
    if (_displayClass in ["RscDisplayMain", "RscDisplayOptions", "RscDisplayInterrupt", "RscDisplayMPInterrupt"]) then {
        private _button = _x displayCtrl _openerIdc;
        if (!isNull _button && {ctrlEnabled _button}) exitWith { _result = ["button", _idd, _button]; };
        private _hub = _x displayCtrl 101;
        if (_displayClass in ["RscDisplayInterrupt", "RscDisplayMPInterrupt"] && {!isNull _hub} && {ctrlEnabled _hub}) exitWith {
            _result = ["hub", _idd, _hub];
        };
    };
    if ((_result select 0) != "") exitWith {};
    if (ctrlIDD _x == 313 && {_edenAction != ""}) exitWith { _result = ["eden", _idd, controlNull]; };
} forEach _displays;

_result
