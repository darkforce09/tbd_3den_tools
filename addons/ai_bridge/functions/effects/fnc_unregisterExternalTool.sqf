#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_unregisterExternalTool.sqf
    Author: Darkforce
    Description:
        Removes one external mod AI tool from the registry and pushes the full
        set to Rust when something was removed.
    Parameter(s):
        _name (String): Tool name as registered (case-insensitive)
    Returns:
        Boolean: true when a tool was removed
*/

params [["_name", "", [""]]];

private _registry = STATE get "externalTools";
_name = toLower _name;
if !(_name in _registry) exitWith {false};
_registry deleteAt _name;
call FUNC(syncExternalTools);
true
