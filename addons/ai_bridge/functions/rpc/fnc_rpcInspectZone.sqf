#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_rpcInspectZone.sqf
    Author: Darkforce
    Description:
        inspect_zone RPC: when the request carries no zone, sets a default 400m
        focus zone at the cursor first, then runs the live zone inspection.
    Parameter(s):
        _params (HashMap): {zone: FocusZone (optional), grid_steps: Number}
    Returns:
        HashMap: InspectZoneResponse structure
*/

params [["_params", createHashMap, [createHashMap]]];

private _zone = _params get "zone";
if (isNil "_zone" || {!(_zone isEqualType createHashMap)}) then {
    _params set ["zone", [[], 200, 200, 0, [], false, "rpc"] call FUNC(setFocusZone)];
};

[_params] call FUNC(inspectZone)
