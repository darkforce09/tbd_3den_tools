#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_onFrame.sqf
    Author: Darkforce
    Description:
        Per-frame 3DEN tick shared by EachFrame and 2D Map Draw. Captures exact
        right-click context menu world coordinates, drains pending Rust -> SQF
        RPC requests, and periodically refreshes the cached 3DEN context.
    Parameter(s): None
    Returns: None
*/

disableSerialization;
private _disp = findDisplay 313;
if (!isNull _disp) then {
    private _ctxCtrl = _disp displayCtrl 1100;
    private _wasShown = uiNamespace getVariable [QGVAR(ctxWasShown), false];
    private _nowShown = !isNull _ctxCtrl && {ctrlShown _ctxCtrl};
    if (_nowShown && {!_wasShown}) then {
        private _menuData = +(uiNamespace getVariable ["bis_fnc_3DENEntityMenu_data", []]);
        private _mapCtrl = _disp displayCtrl 51;
        private _mapOpen = !isNull _mapCtrl && {ctrlShown _mapCtrl};
        private _clickAsl = [0, 0, 0];

        if (count _menuData >= 1 && {(_menuData select 0) isEqualType []} && {count (_menuData select 0) >= 2}) then {
            private _mp = _menuData select 0;
            private _mx = _mp select 0;
            private _my = _mp select 1;
            _clickAsl = [_mx, _my, getTerrainHeightASL [_mx, _my]];
        } else {
            if (_mapOpen) then {
                private _w2 = _mapCtrl ctrlMapScreenToWorld getMousePosition;
                private _wx = _w2 param [0, 0];
                private _wy = _w2 param [1, 0];
                _clickAsl = [_wx, _wy, getTerrainHeightASL [_wx, _wy]];
            } else {
                private _ag = screenToWorld getMousePosition;
                _clickAsl = AGLToASL _ag;
            };
        };

        uiNamespace setVariable [QGVAR(lastRightClick), [_menuData, _clickAsl, _mapOpen, diag_tickTime]];
    };
    uiNamespace setVariable [QGVAR(ctxWasShown), _nowShown];

    // Drive active Alt+Drag sightline / Alt+Shift+Drag focus zone every frame via getMousePosition.
    private _dragSt = uiNamespace getVariable QGVAR(probeDragState);
    if (!isNil "_dragSt") then {
        private _mPos = getMousePosition;
        private _mx = _mPos param [0, 0.5];
        private _my = _mPos param [1, 0.5];
        private _mapCtrlDrag = _disp displayCtrl 51;
        if (!isNull _mapCtrlDrag && {ctrlShown _mapCtrlDrag}) then {
            ["move2d", _mapCtrlDrag, 0, _mx, _my, false, false, false] call FUNC(probeMouseHandler);
        } else {
            ["move3d", _disp, 0, _mx, _my, false, false, false] call FUNC(probeMouseHandler);
        };
    };
};

private _now = diag_tickTime;
private _lastPoll = uiNamespace getVariable [QGVAR(lastPollTick), -1];
if ((_now - _lastPoll) < 0.015) exitWith {};
uiNamespace setVariable [QGVAR(lastPollTick), _now];

// Ensure world init is synced if user switched terrains.
if (worldName != "" && {(uiNamespace getVariable [QGVAR(lastInitWorld), ""]) != worldName}) then {
    private _worldInit = call FUNC(collectWorldInit);
    (["terrain.init_world", _worldInit] call EFUNC(main,callExtension)) params ["_ok"];
    if (_ok) then {
        uiNamespace setVariable [QGVAR(lastInitWorld), worldName];
    };
};

call FUNC(drainPendingRpc);

private _lastPush = uiNamespace getVariable [QGVAR(lastContextTick), -1];
if ((_now - _lastPush) >= 0.80) then {
    uiNamespace setVariable [QGVAR(lastContextTick), _now];
    [false] call FUNC(pushContext);
};
