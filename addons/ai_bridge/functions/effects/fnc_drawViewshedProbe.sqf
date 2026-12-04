#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_drawViewshedProbe.sqf
    Author: Darkforce
    Description:
        Renderer: active Alt+Click viewshed probe (radial clear/blocked spokes and
        visibility label).
    Parameter(s):
        _mapCtrl (Control): 2D Map control when _is3D is false
        _is3D    (Boolean): true inside Draw3D, false inside Map Draw
    Returns: None
*/

params [
    ["_mapCtrl", controlNull, [controlNull]],
    ["_is3D", false, [false]]
];

private _vsProbe = STATE get "viewshedProbe";
private _vsRays = STATE getOrDefault ["viewshedRenderRays", []];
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
