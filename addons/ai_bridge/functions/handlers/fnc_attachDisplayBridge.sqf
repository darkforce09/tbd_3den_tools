#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_attachDisplayBridge.sqf
    Author: Darkforce
    Description:
        Called from Extended_DisplayLoad_EventHandlers for menus, options,
        server browser, MP lobby, briefing, 3DEN, and live mission displays.
        Ensures the bridge is initialized and drives RPC draining from the
        per-frame Draw event of a hidden zero-size map control owned by the
        display. Scheduled scripts never run at the main menu (no mission is
        loaded with -skipIntro), so a spawned poll loop would stall there; UI
        Draw events fire every rendered frame in every context and die with
        the display.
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

private _ticker = _display ctrlCreate ["RscMapControl", -1];
_ticker ctrlSetPosition [0, 0, 0, 0];
_ticker ctrlCommit 0;
_ticker ctrlAddEventHandler ["Draw", {
    call (uiNamespace getVariable QFUNC(tickDisplayBridge));
}];
