#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_executeRpc.sqf
    Author: Darkforce
    Description:
        Dispatches a main-thread SQF RPC job requested by the Rust AI Bridge
        coordinator through the registered method table.
    Parameter(s):
        _method (String):  Action identifier
        _params (HashMap): Action parameters (request DTO)
    Returns:
        Any: JSON-serializable action response data
*/

params [
    ["_method", "", [""]],
    ["_params", createHashMap, [createHashMap]]
];

private _fncName = (STATE get "rpcMethods") getOrDefault [_method, ""];
if (_fncName == "") then {
    throw format ["Unknown SQF RPC method '%1'", _method];
};

[_params] call RESOLVE_FNC(_fncName)
