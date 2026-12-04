#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_attachDisplayBridge.sqf
    Author: Darkforce
    Description:
        Called from Extended_DisplayLoad_EventHandlers for menus, MP lobby,
        briefing, 3DEN, and live mission displays. Ensures the bridge is
        initialized and runs a deduplicated uiSleep poll loop tied to the
        display lifetime so RPCs remain responsive even when simulation is
        paused (Main Menu, Host Settings, MP Role Assignment, Briefing).
    Parameter(s):
        _display (Display): Newly loaded Arma 3 display
    Returns: None
*/

disableSerialization;
params [["_display", displayNull, [displayNull]]];

if (isNull _display) exitWith {};

call FUNC(initBridge);

private _idd = ctrlIDD _display;
private _boundMap = STATE get "boundUiDisplays";
private _prevDisp = _boundMap getOrDefault [_idd, displayNull];
if (!isNull _prevDisp && {_prevDisp isEqualTo _display}) exitWith {};
_boundMap set [_idd, _display];

[_display, _idd] spawn {
    disableSerialization;
    params ["_disp", "_dispIdd"];
    private _lastCtx = -1;
    while { !isNull _disp } do {
        if (isNil QFUNC(drainPendingRpc)) then {
            private _initMain = uiNamespace getVariable QEFUNC(main,init3DEN);
            if (!isNil "_initMain") then { call _initMain; };
        };
        private _drainFnc = uiNamespace getVariable QFUNC(drainPendingRpc);
        if (!isNil "_drainFnc") then { call _drainFnc; };
        if ((diag_tickTime - _lastCtx) >= 0.5) then {
            _lastCtx = diag_tickTime;
            private _ctxFnc = uiNamespace getVariable QFUNC(pushContext);
            if (!isNil "_ctxFnc") then { call _ctxFnc; };
        };
        uiSleep 0.05;
    };
    private _map = STATE get "boundUiDisplays";
    if ((_map getOrDefault [_dispIdd, displayNull]) isEqualTo _disp) then {
        _map deleteAt _dispIdd;
    };
};
