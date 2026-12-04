#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_zoneCorners.sqf
    Author: Darkforce
    Description:
        Returns the four world-space corners of a FocusZone's oriented bounding
        rectangle (center, width, height, clockwise angle).
    Parameter(s):
        _zone (HashMap): FocusZone structure
    Returns:
        Array: [[x, y], [x, y], [x, y], [x, y]] in drawing order
*/

params [["_zone", createHashMap, [createHashMap]]];

private _cAsl = _zone getOrDefault ["center_xy_asl", [0, 0, 0]];
private _cx = _cAsl select 0;
private _cy = _cAsl select 1;
private _hw = (_zone getOrDefault ["width_m", 400]) * 0.5;
private _hh = (_zone getOrDefault ["height_m", 400]) * 0.5;
private _ang = _zone getOrDefault ["angle_deg", 0];
private _ca = cos (-_ang);
private _sa = sin (-_ang);

[[-_hw, -_hh], [_hw, -_hh], [_hw, _hh], [-_hw, _hh]] apply {
    _x params ["_lx", "_ly"];
    [_cx + (_lx * _ca) - (_ly * _sa), _cy + (_lx * _sa) + (_ly * _ca)]
}
