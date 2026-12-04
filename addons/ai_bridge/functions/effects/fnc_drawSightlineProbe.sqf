#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_drawSightlineProbe.sqf
    Author: Darkforce
    Description:
        Renderer: active Alt+Drag sightline probe (clear ray, occluded shadow, hit
        marker, and status label).
    Parameter(s):
        _mapCtrl (Control): 2D Map control when _is3D is false
        _is3D    (Boolean): true inside Draw3D, false inside Map Draw
    Returns: None
*/

params [
    ["_mapCtrl", controlNull, [controlNull]],
    ["_is3D", false, [false]]
];

private _losProbe = STATE get "losProbe";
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
