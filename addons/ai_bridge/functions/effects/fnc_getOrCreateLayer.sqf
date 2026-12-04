#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_getOrCreateLayer.sqf
    Author: Darkforce
    Description:
        Returns the id of the root-level 3DEN layer with the given name,
        creating it when missing.
    Parameter(s):
        _name (String): Layer name
    Returns:
        Number: Layer id, or -1 for an empty name
*/

params [["_name", "", [""]]];

if (_name == "") exitWith { -1 };

private _found = -1;
{
    if (((_x get3DENAttribute "name") param [0, ""]) == _name) exitWith {
        _found = _x;
    };
} forEach (all3DENEntities param [6, []]);

if (_found < 0) then {
    _found = -1 add3DENLayer _name;
};
_found
