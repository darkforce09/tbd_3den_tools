#include "\z\tbd_3den_tools\addons\main\script_component.hpp"
/*
    File: fnc_runSystems.sqf
    Author: Darkforce
    Description:
        Runs every registered system whose interval has elapsed. Called from both
        EachFrame and the 2D map Draw event; the diag_frameNo guard keeps it to a
        single pass per frame when both fire.
    Parameter(s): None
    Returns: None
*/

private _state = STATE;
if ((_state get "lastSystemsFrame") == diag_frameNo) exitWith {};
_state set ["lastSystemsFrame", diag_frameNo];

private _now = diag_tickTime;
{
    _x params ["", "_fncName", "_interval", "_lastRun"];
    if ((_now - _lastRun) >= _interval) then {
        _x set [3, _now];
        [_now] call RESOLVE_FNC(_fncName);
    };
} forEach (_state get "systems");
