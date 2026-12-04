#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_renderProbes.sqf
    Author: Darkforce
    Description:
        Renders active interactive tactical planning visuals in both the 2D Map
        (IDC 51) and 3D Viewport (Draw3D):
        - AI Focus Zone (oriented rectangle, ellipse, polygon, or drag rubber-band)
        - Alt + Drag 3D Sightline Probe (green clear ray, red occluded shadow, hit marker)
        - Alt + Click Viewshed Probe (36 radial green/red visibility spokes)
    Parameter(s):
        _mapCtrl (Control): 2D Map control when _is3D is false
        _is3D    (Boolean): true inside Draw3D, false inside Map Draw
    Returns: None
*/

params [
    ["_mapCtrl", controlNull, [controlNull]],
    ["_is3D", false, [false]]
];

// 1. Live Alt+Shift+Drag Focus Zone preview rubber-band on 2D Map / 3D View.
private _preview = uiNamespace getVariable QGVAR(focusPreview);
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

// 2. Active AI Focus Zone.
private _fZone = uiNamespace getVariable QGVAR(focusZone);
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
        private _ca = cos (-_ang);
        private _sa = sin (-_ang);
        private _corners = [[-_hw, -_hh], [_hw, -_hh], [_hw, _hh], [-_hw, _hh]] apply {
            _x params ["_lx", "_ly"];
            [_cx + (_lx * _ca) - (_ly * _sa), _cy + (_lx * _sa) + (_ly * _ca)]
        };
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

// 3. Active Alt + Click Viewshed Probe.
private _vsProbe = uiNamespace getVariable QGVAR(viewshedProbe);
private _vsRays = uiNamespace getVariable [QGVAR(viewshedRenderRays), []];
if (!isNil "_vsProbe" && {_vsProbe isEqualType createHashMap}) then {
    private _obsAsl = _vsProbe getOrDefault ["observer_xy_asl", [0, 0, 0]];
    private _visPct = round ((_vsProbe getOrDefault ["visible_fraction", 0]) * 100);
    private _maxR = round (_vsProbe getOrDefault ["max_range_m", 800]);

    if (!_is3D && {!isNull _mapCtrl}) then {
        _mapCtrl drawEllipse [[_obsAsl select 0, _obsAsl select 1, 0], _maxR, _maxR, 0, [0.2, 0.95, 0.45, 0.45], ""];
        {
            _x params ["_pObs", "_pHit", "_pEnd", "_fullClr"];
            _mapCtrl drawLine [[_pObs select 0, _pObs select 1, 0], [_pHit select 0, _pHit select 1, 0], [0.18, 0.95, 0.38, 0.55]];
            if (!_fullClr) then {
                _mapCtrl drawLine [[_pHit select 0, _pHit select 1, 0], [_pEnd select 0, _pEnd select 1, 0], [0.95, 0.22, 0.22, 0.45]];
            };
        } forEach _vsRays;

        _mapCtrl drawIcon [
            "\a3\ui_f\data\map\markers\military\triangle_CA.paa",
            [0.2, 1.0, 0.45, 1.0],
            [_obsAsl select 0, _obsAsl select 1, 0],
            22,
            22,
            0,
            format ["VIEWSHED %1%% vis (%2m)", _visPct, _maxR],
            1,
            0.042,
            "RobotoCondensedBold",
            "right"
        ];
    } else {
        private _obsAgl = ASLToAGL _obsAsl;
        {
            _x params ["_pObs", "_pHit", "_pEnd", "_fullClr"];
            drawLine3D [ASLToAGL _pObs, ASLToAGL _pHit, [0.18, 0.95, 0.38, 0.8], 4];
            if (!_fullClr) then {
                drawLine3D [ASLToAGL _pHit, ASLToAGL _pEnd, [0.95, 0.22, 0.22, 0.55], 3];
            };
        } forEach _vsRays;

        drawIcon3D [
            "\a3\ui_f\data\map\markers\military\triangle_CA.paa",
            [0.2, 1.0, 0.45, 1.0],
            [_obsAgl select 0, _obsAgl select 1, (_obsAgl select 2) + 1.5],
            0.85,
            0.85,
            0,
            format ["VIEWSHED %1%% vis (%2m)", _visPct, _maxR],
            1,
            0.034,
            "RobotoCondensedBold"
        ];
    };
};

// 4. Active Alt + Drag 3D Sightline Probe.
private _losProbe = uiNamespace getVariable QGVAR(losProbe);
if (!isNil "_losProbe" && {_losProbe isEqualType createHashMap}) then {
    private _pFrom = _losProbe getOrDefault ["from_xy_asl", [0, 0, 0]];
    private _pTo = _losProbe getOrDefault ["to_xy_asl", [0, 0, 0]];
    private _pHit = _losProbe getOrDefault ["hit_pos_asl", _pTo];
    private _clr = _losProbe getOrDefault ["clear", true];
    private _vis = round ((_losProbe getOrDefault ["visibility", 1]) * 100);
    private _d3 = round (_losProbe getOrDefault ["distance_3d_m", 0]);
    private _bType = _losProbe getOrDefault ["blocker_type", "none"];

    private _statusTxt = if (_clr) then {
        format ["LOS CLEAR %1m (vis %2%%)", _d3, _vis]
    } else {
        private _hitDist = round (_pFrom vectorDistance _pHit);
        format ["LOS BLOCKED @ %1m / %2m (%3)", _hitDist, _d3, _bType]
    };
    private _mainCol = if (_clr) then { [0.15, 1.0, 0.35, 0.98] } else { [1.0, 0.25, 0.2, 0.98] };

    if (!_is3D && {!isNull _mapCtrl}) then {
        _mapCtrl drawLine [[_pFrom select 0, _pFrom select 1, 0], [_pHit select 0, _pHit select 1, 0], [0.15, 1.0, 0.35, 0.95]];
        if (!_clr) then {
            _mapCtrl drawLine [[_pHit select 0, _pHit select 1, 0], [_pTo select 0, _pTo select 1, 0], [1.0, 0.22, 0.18, 0.92]];
            _mapCtrl drawIcon [
                "\a3\ui_f\data\map\markers\military\warning_CA.paa",
                [1.0, 0.25, 0.2, 1.0],
                [_pHit select 0, _pHit select 1, 0],
                20,
                20,
                0,
                "",
                1,
                0.03,
                "RobotoCondensedBold",
                "right"
            ];
        };
        _mapCtrl drawIcon [
            "\a3\ui_f\data\map\markers\military\dot_CA.paa",
            _mainCol,
            [_pTo select 0, _pTo select 1, 0],
            20,
            20,
            0,
            _statusTxt,
            1,
            0.044,
            "RobotoCondensedBold",
            "right"
        ];
    } else {
        private _aglFrom = ASLToAGL _pFrom;
        private _aglHit = ASLToAGL _pHit;
        private _aglTo = ASLToAGL _pTo;

        drawLine3D [_aglFrom, _aglHit, [0.15, 1.0, 0.35, 0.98], 6];
        drawIcon3D [
            "\a3\ui_f\data\map\markers\military\dot_CA.paa",
            [0.2, 0.95, 1.0, 0.95],
            _aglFrom,
            0.7,
            0.7,
            0,
            "OBS (+1.8m)",
            1,
            0.03,
            "RobotoCondensedBold"
        ];
        if (!_clr) then {
            drawLine3D [_aglHit, _aglTo, [1.0, 0.22, 0.18, 0.95], 6];
            drawIcon3D [
                "\a3\ui_f\data\map\markers\military\warning_CA.paa",
                [1.0, 0.25, 0.2, 1.0],
                _aglHit,
                0.85,
                0.85,
                0,
                format ["HIT: %1", _bType],
                1,
                0.032,
                "RobotoCondensedBold"
            ];
        };
        drawIcon3D [
            "\a3\ui_f\data\map\markers\military\dot_CA.paa",
            _mainCol,
            [_aglTo select 0, _aglTo select 1, (_aglTo select 2) + 0.8],
            0.8,
            0.8,
            0,
            _statusTxt,
            1,
            0.035,
            "RobotoCondensedBold"
        ];
    };
};
