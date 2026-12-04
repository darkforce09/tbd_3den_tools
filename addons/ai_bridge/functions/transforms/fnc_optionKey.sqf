#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_optionKey.sqf
    Author: Darkforce
    Description:
        Derives the settings key of an engine options control from its class
        name: the optional "CA_" prefix is dropped, then a "Text" prefix for
        labels, or a "Value", "Slider", or "Combo" prefix for value controls
        (CA_TextShadowDetail and CA_ValueShadowDetail share "ShadowDetail").
    Parameter(s):
        _className (String): Control class name
        _isLabel (Boolean): true for label controls
    Returns:
        String: Key, or "" when a label class has no "Text" prefix
*/

params [["_className", "", [""]], ["_isLabel", false, [false]]];

private _name = _className;
if ((_name select [0, 3]) == "CA_") then {
    _name = _name select [3];
};

if (_isLabel) exitWith {
    if ((_name select [0, 4]) == "Text") then { _name select [4] } else { "" }
};

private _key = _name;
{
    private _len = count _x;
    if ((_name select [0, _len]) == _x && {count _name > _len}) exitWith {
        _key = _name select [_len];
    };
} forEach ["Value", "Slider", "Combo"];

_key
