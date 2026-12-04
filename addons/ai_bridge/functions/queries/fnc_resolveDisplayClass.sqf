#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_resolveDisplayClass.sqf
    Author: Darkforce
    Description:
        Returns the config class of an open display. BIS_fnc_initDisplay
        stores every display it initializes in uiNamespace under its class
        name; the candidates are the display classes any loaded mod registers
        in Extended_DisplayLoad_EventHandlers.
    Parameter(s):
        _display (Display): Open display
    Returns:
        String: Display class, or "" when unknown
*/

disableSerialization;
params [["_display", displayNull, [displayNull]]];

private _class = "";
{
    private _name = configName _x;
    if ((uiNamespace getVariable [_name, displayNull]) isEqualTo _display) exitWith {
        _class = _name;
    };
} forEach ("true" configClasses (configFile >> "Extended_DisplayLoad_EventHandlers"));

_class
