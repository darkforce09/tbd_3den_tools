#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_setFocusZone.sqf
    Author: Darkforce
    Description:
        Sets or updates the active AI Focus Zone in 3DEN (from menu action,
        Alt+Shift+Drag gesture, context menu, or inspect_zone fallback): resolves
        the center (polygon bounds, explicit, or cursor), builds the zone, stores
        it, and immediately syncs the updated context to the Rust AI Bridge.
    Parameter(s):
        _centerXY    (Array):   [x, y] center, or [] to use current cursor/map target
        _halfWidthM  (Number):  Half-width in meters (default 200 -> 400m full width)
        _halfHeightM (Number):  Half-height in meters (default 200 -> 400m full height)
        _angleDeg    (Number):  Clockwise rotation in degrees
        _polygonXY   (Array):   Optional polygon [[x, y], ...] vertices
        _notify      (Boolean): Show 3DEN notification toast
        _source      (String):  Source tag (default "user_menu")
        _label       (String):  Zone label
    Returns:
        HashMap: FocusZone structure
*/

params [
    ["_centerXY", [], [[]]],
    ["_halfWidthM", 200, [0]],
    ["_halfHeightM", 200, [0]],
    ["_angleDeg", 0, [0]],
    ["_polygonXY", [], [[]]],
    ["_notify", true, [false]],
    ["_source", "user_menu", [""]],
    ["_label", "AI Focus Zone", [""]]
];

private _centerAsl = [0, 0, 0];
if (count _polygonXY >= 3) then {
    ([_polygonXY] call FUNC(pointsBounds)) params ["_minX", "_minY", "_maxX", "_maxY"];
    _centerAsl = [0.5 * (_minX + _maxX), 0.5 * (_minY + _maxY), 0];
    _halfWidthM = ((_maxX - _minX) * 0.5) max 10;
    _halfHeightM = ((_maxY - _minY) * 0.5) max 10;
} else {
    if (count _centerXY >= 2) then {
        _centerAsl = [_centerXY select 0, _centerXY select 1, 0];
    } else {
        disableSerialization;
        private _disp = findDisplay 313;
        private _mapCtrl = if (!isNull _disp) then { _disp displayCtrl 51 } else { controlNull };
        private _w2 = if (!isNull _mapCtrl && {ctrlShown _mapCtrl}) then {
            _mapCtrl ctrlMapScreenToWorld getMousePosition
        } else {
            screenToWorld [0.5, 0.5]
        };
        _centerAsl = [_w2 param [0, worldSize * 0.5], _w2 param [1, worldSize * 0.5], 0];
    };
};
_centerAsl set [2, getTerrainHeightASL [_centerAsl select 0, _centerAsl select 1]];

private _zone = [_centerAsl, _halfWidthM, _halfHeightM, _angleDeg, _polygonXY, _source, _label] call FUNC(buildFocusZone);

STATE set ["focusZone", _zone];
call FUNC(pushContext);

if (_notify && {is3DEN}) then {
    [format [localize LSTRING(Msg_FocusSet), round (_centerAsl select 0), round (_centerAsl select 1), round (_zone get "width_m"), round (_zone get "height_m")], 0] call BIS_fnc_3DENNotification;
};

_zone
