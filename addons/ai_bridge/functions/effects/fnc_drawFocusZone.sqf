#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_drawFocusZone.sqf
    Author: Darkforce
    Description:
        Renderer: active AI Focus Zone (rectangle, ellipse, or polygon on the 2D
        map; oriented outline with label in 3D).
    Parameter(s):
        _mapCtrl (Control): 2D Map control when _is3D is false
        _is3D    (Boolean): true inside Draw3D, false inside Map Draw
    Returns: None
*/

params [
    ["_mapCtrl", controlNull, [controlNull]],
    ["_is3D", false, [false]]
];

private _fZone = STATE get "focusZone";
if (!isNil "_fZone" && {_fZone isEqualType createHashMap}) then {
    private _shape = _fZone getOrDefault ["shape", "rectangle"];
    private _cAsl = _fZone getOrDefault ["center_xy_asl", [0, 0, 0]];
    private _cx = _cAsl select 0;
    private _cy = _cAsl select 1;
    private _hw = (_fZone getOrDefault ["width_m", 400]) * 0.5;
    private _hh = (_fZone getOrDefault ["height_m", 400]) * 0.5;
    private _ang = _fZone getOrDefault ["angle_deg", 0];
    private _lbl = _fZone getOrDefault ["label", "AI FOCUS ZONE"];
    if (_lbl == "") then { _lbl = "AI FOCUS ZONE"; };

    if (!_is3D && {!isNull _mapCtrl}) then {
        if (_shape == "polygon") then {
            private _poly = (_fZone getOrDefault ["polygon_xy", []]) apply { [_x select 0, _x select 1, 0] };
            if (count _poly >= 3) then {
                _mapCtrl drawPolygon [_poly, [0.15, 0.82, 1.0, 0.9]];
            };
        } else {
            if (_shape == "ellipse") then {
                _mapCtrl drawEllipse [[_cx, _cy, 0], _hw, _hh, _ang, [0.15, 0.82, 1.0, 0.9], ""];
            } else {
                _mapCtrl drawRectangle [[_cx, _cy, 0], _hw, _hh, _ang, [0.15, 0.82, 1.0, 0.9], ""];
            };
        };
        _mapCtrl drawIcon [
            "\a3\ui_f\data\map\markers\military\box_CA.paa",
            [0.15, 0.82, 1.0, 0.95],
            [_cx, _cy + _hh, 0],
            18,
            18,
            0,
            format ["%1 (%2m x %3m)", _lbl, round (_hw * 2), round (_hh * 2)],
            1,
            0.042,
            "RobotoCondensedBold",
            "right"
        ];
    } else {
        private _corners = [_fZone] call FUNC(zoneCorners);
        for "_i" from 0 to 3 do {
            private _pA = _corners select _i;
            private _pB = _corners select ((_i + 1) mod 4);
            for "_seg" from 0 to 7 do {
                private _t0 = _seg / 8;
                private _t1 = (_seg + 1) / 8;
                private _x0 = (_pA select 0) + _t0 * ((_pB select 0) - (_pA select 0));
                private _y0 = (_pA select 1) + _t0 * ((_pB select 1) - (_pA select 1));
                private _x1 = (_pA select 0) + _t1 * ((_pB select 0) - (_pA select 0));
                private _y1 = (_pA select 1) + _t1 * ((_pB select 1) - (_pA select 1));
                drawLine3D [[_x0, _y0, 2.5], [_x1, _y1, 2.5], [0.15, 0.82, 1.0, 0.9], 4];
            };
        };
        drawIcon3D [
            "\a3\ui_f\data\map\markers\military\box_CA.paa",
            [0.15, 0.82, 1.0, 0.95],
            [_cx, _cy, 12.0],
            0.7,
            0.7,
            0,
            format ["%1 (%2m x %3m)", _lbl, round (_hw * 2), round (_hh * 2)],
            1,
            0.032,
            "RobotoCondensedBold"
        ];
    };
};
