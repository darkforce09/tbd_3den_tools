#include "\z\tbd_3den_tools\addons\main\script_component.hpp"
/*
    File: fnc_registerSystem.sqf
    Author: Darkforce
    Description:
        Registers (or replaces, by name) a per-frame 3DEN system. Systems run in
        registration order at most once per frame, driven by EachFrame and by the
        2D map Draw event (the open map pauses EachFrame).
    Parameter(s):
        _name     (String): Unique system name (e.g. "ai_bridge.rpc_drain")
        _fncName  (String): Function variable name, called with [_tickTime]
        _interval (Number): Minimum seconds between runs (0 = every frame)
    Returns: None
*/

params [
    ["_name", "", [""]],
    ["_fncName", "", [""]],
    ["_interval", 0, [0]]
];

if (_name == "") exitWith {};

private _systems = STATE get "systems";
private _entry = [_name, _fncName, _interval, -1];
private _idx = _systems findIf { (_x select 0) == _name };
if (_idx < 0) then {
    _systems pushBack _entry;
} else {
    _systems set [_idx, _entry];
};
