#include "\z\tbd_3den_tools\addons\main\script_component.hpp"
/*
    File: fnc_registerRenderer.sqf
    Author: Darkforce
    Description:
        Registers (or replaces, by name) a 3DEN renderer. Renderers run in
        registration order inside Draw3D (with [controlNull, true]) and inside the
        2D map Draw event (with [_mapCtrl, false]).
    Parameter(s):
        _name    (String): Unique renderer name (e.g. "ai_bridge.focus_zone")
        _fncName (String): Function variable name, called with [_mapCtrl, _is3D]
    Returns: None
*/

params [
    ["_name", "", [""]],
    ["_fncName", "", [""]]
];

if (_name == "") exitWith {};

private _renderers = STATE get "renderers";
private _entry = [_name, _fncName];
private _idx = _renderers findIf { (_x select 0) == _name };
if (_idx < 0) then {
    _renderers pushBack _entry;
} else {
    _renderers set [_idx, _entry];
};
