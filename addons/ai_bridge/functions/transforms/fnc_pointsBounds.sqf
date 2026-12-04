#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_pointsBounds.sqf
    Author: Darkforce
    Description:
        Axis-aligned 2D bounds of a non-empty point list.
    Parameter(s):
        _points (Array): [[x, y, ...], ...]
    Returns:
        Array: [minX, minY, maxX, maxY]
*/

params [["_points", [], [[]]]];

private _xs = _points apply { _x select 0 };
private _ys = _points apply { _x select 1 };
[selectMin _xs, selectMin _ys, selectMax _xs, selectMax _ys]
