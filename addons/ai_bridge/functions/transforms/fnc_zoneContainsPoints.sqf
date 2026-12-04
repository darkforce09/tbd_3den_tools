#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_zoneContainsPoints.sqf
    Author: Darkforce
    Description:
        Batch point-in-zone test for a FocusZone (polygon, ellipse, or oriented
        rectangle with half-extents clamped to >= 5m). The zone rotation is
        resolved once and every point is tested inside a single apply.
    Parameter(s):
        _zone   (HashMap): FocusZone structure
        _points (Array):   [[x, y, ...], ...]
    Returns:
        Array: Booleans aligned with _points
*/

params [
    ["_zone", createHashMap, [createHashMap]],
    ["_points", [], [[]]]
];

private _shape = _zone getOrDefault ["shape", "rectangle"];
private _poly = _zone getOrDefault ["polygon_xy", []];
if (_shape == "polygon" && {count _poly >= 3}) exitWith {
    private _poly3 = _poly apply { [_x select 0, _x select 1, 0] };
    _points apply { [_x select 0, _x select 1, 0] inPolygon _poly3 }
};

private _cAsl = _zone getOrDefault ["center_xy_asl", [0, 0, 0]];
private _cx = _cAsl select 0;
private _cy = _cAsl select 1;
private _hw = ((_zone getOrDefault ["width_m", 400]) * 0.5) max 5.0;
private _hh = ((_zone getOrDefault ["height_m", 400]) * 0.5) max 5.0;
private _ang = _zone getOrDefault ["angle_deg", 0];
private _cosA = cos _ang;
private _sinA = sin _ang;

if (_shape == "ellipse") exitWith {
    _points apply {
        private _dx = (_x select 0) - _cx;
        private _dy = (_x select 1) - _cy;
        private _lx = (_dx * _cosA) - (_dy * _sinA);
        private _ly = (_dx * _sinA) + (_dy * _cosA);
        (((_lx / _hw) ^ 2) + ((_ly / _hh) ^ 2)) <= 1.0
    }
};

_points apply {
    private _dx = (_x select 0) - _cx;
    private _dy = (_x select 1) - _cy;
    private _lx = (_dx * _cosA) - (_dy * _sinA);
    private _ly = (_dx * _sinA) + (_dy * _cosA);
    (abs _lx <= _hw) && {abs _ly <= _hh}
}
