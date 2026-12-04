#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_rpcInvokeExternalTool.sqf
    Author: Darkforce
    Description:
        invoke_external_tool RPC: runs the SQF handler of a registered external
        mod tool as [_args] in unscheduled context. The handler's return value
        is the tool result (nil becomes {}); a throw becomes a tool error.
    Parameter(s):
        _params (HashMap): {tool: String, args: HashMap}
    Returns:
        Any: Handler result
*/

params [["_params", createHashMap, [createHashMap]]];

private _name = _params getOrDefault ["tool", ""];
private _entry = (STATE get "externalTools") getOrDefault [_name, []];
if (_entry isEqualTo []) then {
    throw format ["External tool '%1' is not registered", _name];
};

private _handler = _entry select 2;
private _fnc = if (_handler isEqualType {}) then {_handler} else {RESOLVE_FNC(_handler)};
if (_fnc isEqualTo {}) then {
    throw format ["Handler '%1' of external tool '%2' is not defined", _handler, _name];
};

private _args = _params getOrDefault ["args", createHashMap];
if !(_args isEqualType createHashMap) then {
    _args = createHashMap;
};

private _result = [_args] call _fnc;
if (isNil "_result") then {createHashMap} else {_result}
