#include "\z\tbd_3den_tools\addons\main\script_component.hpp"
/*
    File: fnc_runRenderers.sqf
    Author: Darkforce
    Description:
        Runs every registered renderer in registration order.
    Parameter(s):
        _mapCtrl (Control): 2D map control when _is3D is false, controlNull otherwise
        _is3D    (Boolean): true inside Draw3D, false inside the 2D map Draw event
    Returns: None
*/

params [
    ["_mapCtrl", controlNull, [controlNull]],
    ["_is3D", true, [false]]
];

{
    [_mapCtrl, _is3D] call RESOLVE_FNC(_x select 1);
} forEach (STATE get "renderers");
