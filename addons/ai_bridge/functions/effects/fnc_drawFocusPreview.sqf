#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_drawFocusPreview.sqf
    Author: Darkforce
    Description:
        Renderer: live Alt+Shift+Drag focus zone rubber-band on the 2D map or in 3D.
    Parameter(s):
        _mapCtrl (Control): 2D Map control when _is3D is false
        _is3D    (Boolean): true inside Draw3D, false inside Map Draw
    Returns: None
*/

params [
    ["_mapCtrl", controlNull, [controlNull]],
    ["_is3D", false, [false]]
];

private _preview = STATE get "focusPreview";
if (!isNil "_preview" && {_preview isEqualType []} && {count _preview == 2}) then {
    _preview params ["_pA", "_pB"];
    private _cx = 0.5 * ((_pA select 0) + (_pB select 0));
    private _cy = 0.5 * ((_pA select 1) + (_pB select 1));
    private _hw = abs ((_pB select 0) - (_pA select 0)) * 0.5;
    private _hh = abs ((_pB select 1) - (_pA select 1)) * 0.5;
    if (!_is3D && {!isNull _mapCtrl}) then {
        _mapCtrl drawRectangle [[_cx, _cy, 0], _hw, _hh, 0, [0.15, 0.82, 1.0, 0.95], ""];
    } else {
        private _c1 = [_cx - _hw, _cy - _hh, 2.5];
        private _c2 = [_cx + _hw, _cy - _hh, 2.5];
        private _c3 = [_cx + _hw, _cy + _hh, 2.5];
        private _c4 = [_cx - _hw, _cy + _hh, 2.5];
        drawLine3D [_c1, _c2, [0.15, 0.82, 1.0, 0.95], 4];
        drawLine3D [_c2, _c3, [0.15, 0.82, 1.0, 0.95], 4];
        drawLine3D [_c3, _c4, [0.15, 0.82, 1.0, 0.95], 4];
        drawLine3D [_c4, _c1, [0.15, 0.82, 1.0, 0.95], 4];
    };
};
