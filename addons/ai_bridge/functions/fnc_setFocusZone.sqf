#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_setFocusZone.sqf
    Author: Darkforce
    Description:
        Sets or updates the active AI Focus Zone in 3DEN (from menu action,
        Alt+Shift+Drag gesture, or context menu) and immediately syncs the
        updated context to the Rust AI Bridge.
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

private _cx = 0;
private _cy = 0;

if (count _polygonXY >= 3) then {
    private _minX = 1e9;
    private _maxX = -1e9;
    private _minY = 1e9;
    private _maxY = -1e9;
    {
        private _px = _x select 0;
        private _py = _x select 1;
        if (_px < _minX) then { _minX = _px; };
        if (_px > _maxX) then { _maxX = _px; };
        if (_py < _minY) then { _minY = _py; };
        if (_py > _maxY) then { _maxY = _py; };
    } forEach _polygonXY;
    _cx = 0.5 * (_minX + _maxX);
    _cy = 0.5 * (_minY + _maxY);
    _halfWidthM = ((_maxX - _minX) * 0.5) max 10;
    _halfHeightM = ((_maxY - _minY) * 0.5) max 10;
} else {
    if (count _centerXY >= 2) then {
        _cx = _centerXY select 0;
        _cy = _centerXY select 1;
    } else {
        disableSerialization;
        private _disp = findDisplay 313;
        private _mapCtrl = if (!isNull _disp) then { _disp displayCtrl 51 } else { controlNull };
        if (!isNull _mapCtrl && {ctrlShown _mapCtrl}) then {
            private _m2 = _mapCtrl ctrlMapScreenToWorld getMousePosition;
            _cx = _m2 param [0, worldSize * 0.5];
            _cy = _m2 param [1, worldSize * 0.5];
        } else {
            private _ag = screenToWorld [0.5, 0.5];
            _cx = _ag param [0, worldSize * 0.5];
            _cy = _ag param [1, worldSize * 0.5];
        };
    };
};

private _cz = getTerrainHeightASL [_cx, _cy];
private _fullW = (_halfWidthM * 2.0) max 20.0;
private _fullH = (_halfHeightM * 2.0) max 20.0;
private _shape = ["rectangle", "polygon"] select (count _polygonXY >= 3);

private _zone = createHashMapFromArray [
    ["label", _label],
    ["source", _source],
    ["shape", _shape],
    ["center_xy_asl", [
        (round (_cx * 100)) / 100,
        (round (_cy * 100)) / 100,
        (round (_cz * 100)) / 100
    ]],
    ["width_m", (round (_fullW * 10)) / 10],
    ["height_m", (round (_fullH * 10)) / 10],
    ["angle_deg", (round (_angleDeg * 10)) / 10]
];

if (_shape == "polygon") then {
    _zone set ["polygon_xy", _polygonXY];
};

uiNamespace setVariable [QGVAR(focusZone), _zone];
[false] call FUNC(pushContext);

if (_notify && {is3DEN}) then {
    ["3DENNotification", [format [localize LSTRING(Msg_FocusSet), round _cx, round _cy, round _fullW, round _fullH], 0]] call BIS_fnc_3DENNotification;
};

_zone
