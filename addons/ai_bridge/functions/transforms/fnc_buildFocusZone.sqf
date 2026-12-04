#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_buildFocusZone.sqf
    Author: Darkforce
    Description:
        Builds a wire-format FocusZone (rectangle, or polygon when 3+ vertices
        are given) with minimum 20m extents and protocol rounding.
    Parameter(s):
        _centerAsl   (Array):  [x, y, z] center
        _halfWidthM  (Number): Half-width in meters
        _halfHeightM (Number): Half-height in meters
        _angleDeg    (Number): Clockwise rotation in degrees
        _polygonXY   (Array):  Optional polygon [[x, y], ...] vertices
        _source      (String): Source tag
        _label       (String): Zone label
    Returns:
        HashMap: FocusZone structure
*/

params [
    ["_centerAsl", [0, 0, 0], [[]]],
    ["_halfWidthM", 200, [0]],
    ["_halfHeightM", 200, [0]],
    ["_angleDeg", 0, [0]],
    ["_polygonXY", [], [[]]],
    ["_source", "user_menu", [""]],
    ["_label", "AI Focus Zone", [""]]
];

private _isPolygon = count _polygonXY >= 3;
private _zone = createHashMapFromArray [
    ["label", _label],
    ["source", _source],
    ["shape", ["rectangle", "polygon"] select _isPolygon],
    ["center_xy_asl", _centerAsl apply { ROUND_TO(_x,100) }],
    ["width_m", ROUND_TO((_halfWidthM * 2.0) max 20.0,10)],
    ["height_m", ROUND_TO((_halfHeightM * 2.0) max 20.0,10)],
    ["angle_deg", ROUND_TO(_angleDeg,10)]
];

if (_isPolygon) then {
    _zone set ["polygon_xy", _polygonXY];
};

_zone
