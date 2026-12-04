#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_tickWorldInitSync.sqf
    Author: Darkforce
    Description:
        System (and init step): pushes the active world's metadata to the Rust
        spatial cache via terrain.init_world whenever worldName changes.
    Parameter(s): None
    Returns: None
*/

if (worldName == "" || {(STATE get "lastInitWorld") == worldName}) exitWith {};

private _worldInit = [createHashMap] call FUNC(collectWorldInit);
(["terrain.init_world", _worldInit] call EFUNC(main,callExtension)) params ["_ok"];
if (_ok) then {
    STATE set ["lastInitWorld", worldName];
};
