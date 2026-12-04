#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_probeMouseHandler.sqf
    Author: Darkforce
    Description:
        Handles interactive 3DEN mouse gestures in both the 2D Map and 3D Viewport:
        - Alt + Left-Click: Drops a 360-degree observer viewshed probe
        - Alt + Left-Drag:  Measures live 3D sightline (terrain + foliage + buildings)
        - Alt + Shift + Left-Drag: Draws and sets the AI Focus Zone rectangle
    Parameter(s):
        _eventKind  (String):  "down2d"|"move2d"|"up2d"|"down3d"|"move3d"|"up3d"
        _ctrlOrDisp (Any):     Control (IDC 51) or Display (313)
        _button     (Number):  Mouse button index (0 = LMB)
        _xPos       (Number):  Screen X coordinate
        _yPos       (Number):  Screen Y coordinate
        _shift      (Boolean): Shift modifier state
        _ctrl       (Boolean): Ctrl modifier state
        _alt        (Boolean): Alt modifier state
    Returns:
        Boolean: true when event was consumed by AI Bridge probe gestures
*/

params [
    ["_eventKind", "", [""]],
    ["_ctrlOrDisp", controlNull],
    ["_button", 0, [0]],
    ["_xPos", 0.5, [0]],
    ["_yPos", 0.5, [0]],
    ["_shift", false, [false]],
    ["_ctrl", false, [false]],
    ["_alt", false, [false]]
];

private _is2D = _eventKind in ["down2d", "move2d", "up2d"];

private _fnc_toWorldXY = {
    if (_is2D) then {
        private _w = _ctrlOrDisp ctrlMapScreenToWorld [_xPos, _yPos];
        [_w param [0, 0], _w param [1, 0]]
    } else {
        private _ag = screenToWorld [_xPos, _yPos];
        [_ag param [0, 0], _ag param [1, 0]]
    }
};

private _fnc_evalLosSnapshot = {
    params ["_startXY", "_endXY"];
    private _x1 = _startXY select 0;
    private _y1 = _startXY select 1;
    private _x2 = _endXY select 0;
    private _y2 = _endXY select 1;
    private _obsH = 1.8;
    private _tgtH = 1.5;
    private _p1 = [_x1, _y1, (getTerrainHeightASL [_x1, _y1]) + _obsH];
    private _p2 = [_x2, _y2, (getTerrainHeightASL [_x2, _y2]) + _tgtH];

    private _hits = lineIntersectsSurfaces [_p1, _p2, objNull, objNull, true, 1, "VIEW", "FIRE"];
    private _clear = (count _hits) == 0;
    private _hitPos = _p2;
    private _bType = "none";

    if (!_clear) then {
        (_hits select 0) params ["_iPos", "", "_iObj", "_iParent"];
        _hitPos = _iPos;
        private _objRef = [_iParent, _iObj] select (!isNull _iObj);
        if (isNull _objRef) then {
            _bType = "terrain";
        } else {
            private _cls = typeOf _objRef;
            if (_cls != "") then {
                _bType = _cls;
            } else {
                private _mName = (getModelInfo _objRef) param [0, "static_object"];
                _bType = ["static_object", _mName] select (_mName != "");
            };
        };
    };

    private _vis = [objNull, "VIEW"] checkVisibility [_p1, _p2];
    private _d3 = _p1 vectorDistance _p2;

    createHashMapFromArray [
        ["from_xy_asl", [
            (round ((_p1 select 0) * 100)) / 100,
            (round ((_p1 select 1) * 100)) / 100,
            (round ((_p1 select 2) * 100)) / 100
        ]],
        ["to_xy_asl", [
            (round ((_p2 select 0) * 100)) / 100,
            (round ((_p2 select 1) * 100)) / 100,
            (round ((_p2 select 2) * 100)) / 100
        ]],
        ["observer_h_agl", _obsH],
        ["target_h_agl", _tgtH],
        ["clear", _clear],
        ["visibility", (round (_vis * 1000)) / 1000],
        ["distance_3d_m", (round (_d3 * 10)) / 10],
        ["blocker_type", _bType],
        ["hit_pos_asl", [
            (round ((_hitPos select 0) * 100)) / 100,
            (round ((_hitPos select 1) * 100)) / 100,
            (round ((_hitPos select 2) * 100)) / 100
        ]]
    ]
};

if (_eventKind in ["down2d", "down3d"]) exitWith {
    if (_button != 0 || {!_alt} || {_ctrl}) exitWith { false };
    // Preserve vanilla Alt+Drag entity altitude adjustment and Alt+Click asset placement in 3D View.
    if (!_is2D && {(get3DENMouseOver isNotEqualTo []) || {current3DENOperation != ""}}) exitWith { false };
    private _wxy = call _fnc_toWorldXY;
    uiNamespace setVariable [QGVAR(probeDragState), [_shift, _wxy, _wxy, [_xPos, _yPos], false]];
    true
};

if (_eventKind in ["move2d", "move3d"]) exitWith {
    private _st = uiNamespace getVariable QGVAR(probeDragState);
    if (isNil "_st") exitWith { false };

    _st params ["_isShift", "_startXY", "", "_startScr", "_isDragging"];
    private _curXY = call _fnc_toWorldXY;

    if (!_isDragging) then {
        private _scrDist2 = [_xPos, _yPos, 0] distanceSqr [_startScr select 0, _startScr select 1, 0];
        if (_scrDist2 >= 0.000036) then {
            _isDragging = true;
        };
    };

    _st set [2, _curXY];
    _st set [4, _isDragging];
    uiNamespace setVariable [QGVAR(probeDragState), _st];

    if (_isDragging) then {
        if (_isShift) then {
            uiNamespace setVariable [QGVAR(focusPreview), [_startXY, _curXY]];
        } else {
            private _lastRayTick = uiNamespace getVariable [QGVAR(lastProbeRayTick), -1];
            if ((diag_tickTime - _lastRayTick) >= 0.025) then {
                uiNamespace setVariable [QGVAR(lastProbeRayTick), diag_tickTime];
                private _losSnap = [_startXY, _curXY] call _fnc_evalLosSnapshot;
                uiNamespace setVariable [QGVAR(losProbe), _losSnap];
            };
        };
    };
    true
};

if (_eventKind in ["up2d", "up3d"]) exitWith {
    if (_button != 0) exitWith { false };
    private _st = uiNamespace getVariable QGVAR(probeDragState);
    if (isNil "_st") exitWith { false };

    uiNamespace setVariable [QGVAR(probeDragState), nil];
    uiNamespace setVariable [QGVAR(focusPreview), nil];

    _st params ["_isShift", "_startXY", "", "", "_isDragging"];
    private _endXY = call _fnc_toWorldXY;

    if (_isDragging) then {
        if (_isShift) then {
            private _cx = 0.5 * ((_startXY select 0) + (_endXY select 0));
            private _cy = 0.5 * ((_startXY select 1) + (_endXY select 1));
            private _hw = ((abs ((_endXY select 0) - (_startXY select 0))) * 0.5) max 25;
            private _hh = ((abs ((_endXY select 1) - (_startXY select 1))) * 0.5) max 25;
            [[_cx, _cy], _hw, _hh, 0, [], true, "user_drag"] call FUNC(setFocusZone);
        } else {
            private _losSnap = [_startXY, _endXY] call _fnc_evalLosSnapshot;
            uiNamespace setVariable [QGVAR(losProbe), _losSnap];
            [false] call FUNC(pushContext);
        };
    } else {
        // Alt + Click: 360-degree observer viewshed probe (36 radial rays x 5 rings = 180 checks).
        private _ox = _endXY select 0;
        private _oy = _endXY select 1;
        private _obsH = 1.8;
        private _maxR = 800.0;
        private _oz = (getTerrainHeightASL [_ox, _oy]) + _obsH;
        private _pObs = [_ox, _oy, _oz];

        private _sectorNames = ["N", "NE", "E", "SE", "S", "SW", "W", "NW"];
        private _secVis = [0, 0, 0, 0, 0, 0, 0, 0];
        private _secTot = [0, 0, 0, 0, 0, 0, 0, 0];
        private _totChecks = 0;
        private _visChecks = 0;
        private _renderRays = [];

        for "_azIdx" from 0 to 35 do {
            private _ang = _azIdx * 10;
            private _ux = sin _ang;
            private _uy = cos _ang;
            private _sIdx = (floor (((_ang + 22.5) mod 360) / 45)) min 7;

            private _firstBlockedPos = [];
            private _lastEndPos = [_ox + _ux * _maxR, _oy + _uy * _maxR, (getTerrainHeightASL [_ox + _ux * _maxR, _oy + _uy * _maxR]) + 1.5];

            {
                private _rDist = _x;
                private _tx = _ox + _ux * _rDist;
                private _ty = _oy + _uy * _rDist;
                private _pTgt = [_tx, _ty, (getTerrainHeightASL [_tx, _ty]) + 1.5];
                private _hits = lineIntersectsSurfaces [_pObs, _pTgt, objNull, objNull, true, 1, "VIEW", "FIRE"];
                private _clr = (count _hits) == 0;

                _totChecks = _totChecks + 1;
                _secTot set [_sIdx, (_secTot select _sIdx) + 1];
                if (_clr) then {
                    _visChecks = _visChecks + 1;
                    _secVis set [_sIdx, (_secVis select _sIdx) + 1];
                } else {
                    if (count _firstBlockedPos == 0) then {
                        _firstBlockedPos = (_hits select 0) select 0;
                    };
                };
            } forEach [160, 320, 480, 640, 800];

            if (count _firstBlockedPos == 0) then {
                _renderRays pushBack [_pObs, _lastEndPos, _lastEndPos, true];
            } else {
                _renderRays pushBack [_pObs, _firstBlockedPos, _lastEndPos, false];
            };
        };

        private _sectorsMap = createHashMap;
        {
            private _sv = _secVis select _forEachIndex;
            private _stCnt = (_secTot select _forEachIndex) max 1;
            _sectorsMap set [_x, (round ((_sv / _stCnt) * 1000)) / 1000];
        } forEach _sectorNames;

        private _visFrac = (round ((_visChecks / (_totChecks max 1)) * 1000)) / 1000;
        private _vsSnap = createHashMapFromArray [
            ["observer_xy_asl", [
                (round (_ox * 100)) / 100,
                (round (_oy * 100)) / 100,
                (round (_oz * 100)) / 100
            ]],
            ["observer_h_agl", _obsH],
            ["max_range_m", _maxR],
            ["visible_fraction", _visFrac],
            ["sectors", _sectorsMap]
        ];

        uiNamespace setVariable [QGVAR(viewshedProbe), _vsSnap];
        uiNamespace setVariable [QGVAR(viewshedRenderRays), _renderRays];
        [false] call FUNC(pushContext);
    };

    true
};

false
