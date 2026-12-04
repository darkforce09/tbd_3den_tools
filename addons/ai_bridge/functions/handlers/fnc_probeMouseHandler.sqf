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

if (_eventKind in ["down2d", "down3d"]) exitWith {
    if (_button != 0 || {!_alt} || {_ctrl}) exitWith { false };
    // Preserve vanilla Alt+Drag entity altitude adjustment and Alt+Click asset placement in 3D View.
    if (!_is2D && {(get3DENMouseOver isNotEqualTo []) || {current3DENOperation != ""}}) exitWith { false };
    private _wxy = call _fnc_toWorldXY;
    STATE set ["probeDragState", [_shift, _wxy, _wxy, [_xPos, _yPos], false]];
    true
};

if (_eventKind in ["move2d", "move3d"]) exitWith {
    private _st = STATE get "probeDragState";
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
    STATE set ["probeDragState", _st];

    if (_isDragging) then {
        if (_isShift) then {
            STATE set ["focusPreview", [_startXY, _curXY]];
        } else {
            private _lastRayTick = STATE getOrDefault ["lastProbeRayTick", -1];
            if ((diag_tickTime - _lastRayTick) >= 0.025) then {
                STATE set ["lastProbeRayTick", diag_tickTime];
                private _losSnap = [_startXY, _curXY] call FUNC(sampleSightline);
                STATE set ["losProbe", _losSnap];
            };
        };
    };
    true
};

if (_eventKind in ["up2d", "up3d"]) exitWith {
    if (_button != 0) exitWith { false };
    private _st = STATE get "probeDragState";
    if (isNil "_st") exitWith { false };

    STATE deleteAt "probeDragState";
    STATE deleteAt "focusPreview";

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
            private _losSnap = [_startXY, _endXY] call FUNC(sampleSightline);
            STATE set ["losProbe", _losSnap];
            call FUNC(pushContext);
        };
    } else {
        // Alt + Click: 360-degree observer viewshed probe.
        ([_endXY] call FUNC(sampleViewshed)) params ["_vsSnap", "_renderRays"];
        STATE set ["viewshedProbe", _vsSnap];
        STATE set ["viewshedRenderRays", _renderRays];
        call FUNC(pushContext);
    };

    true
};

false
