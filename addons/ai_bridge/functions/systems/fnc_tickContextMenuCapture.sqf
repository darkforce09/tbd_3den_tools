#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_tickContextMenuCapture.sqf
    Author: Darkforce
    Description:
        Per-frame system: when the 3DEN right-click context menu opens, records
        the exact clicked world position (entity menu data, 2D map, or 3D view)
        for the Ask AI dialog and events.
    Parameter(s): None
    Returns: None
*/

disableSerialization;
private _disp = findDisplay 313;
if (isNull _disp) exitWith {};

private _ctxCtrl = _disp displayCtrl 1100;
private _wasShown = STATE getOrDefault ["ctxWasShown", false];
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

    STATE set ["lastRightClick", [_menuData, _clickAsl, _mapOpen, diag_tickTime]];
};
STATE set ["ctxWasShown", _nowShown];
