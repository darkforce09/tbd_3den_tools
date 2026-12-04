#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_rpcClearOverlay.sqf
    Author: Darkforce
    Description:
        clear_overlay RPC: clears the AI overlay and, unless disabled, the focus
        zone and interactive probes.
    Parameter(s):
        _params (HashMap): {clear_probes_and_zone: Boolean (default true)}
    Returns:
        Any: fnc_clearOverlay result
*/

params [["_params", createHashMap, [createHashMap]]];

private _clearProbes = _params getOrDefault ["clear_probes_and_zone", true];
[_clearProbes] call FUNC(clearOverlay)
