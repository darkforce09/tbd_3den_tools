#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_collectKeyBindings.sqf
    Author: Darkforce
    Description:
        Reads every user action of every UserActionGroups group (vanilla and
        modded) with its bound key names (actionKeysNamesArray). Key bindings
        are read-only: the engine key-capture dialog only accepts physical
        keyboard input.
    Parameter(s): None
    Returns:
        Array: SettingEntry HashMaps
*/

private _entries = [];
{
    private _group = getText (_x >> "name");
    {
        _entries pushBack createHashMapFromArray [
            ["key", _x],
            ["label", _x],
            ["group", _group],
            ["kind", "keybind"],
            ["value", actionKeysNamesArray _x],
            ["editable", false]
        ];
    } forEach getArray (_x >> "group");
} forEach ("true" configClasses (configFile >> "UserActionGroups"));

_entries
