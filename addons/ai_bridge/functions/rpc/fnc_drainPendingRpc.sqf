#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_drainPendingRpc.sqf
    Author: Darkforce
    Description:
        Polls ai_bridge.poll for up to 4 queued Rust -> SQF main-thread RPC jobs
        per invocation, executes each via fnc_executeRpc, and delivers structured
        JSON responses back through ai_bridge.complete.
    Parameter(s): None
    Returns: None
*/

// Unscheduled drains finish within one frame, so a guard from an earlier frame means a handler
// died with a script error; ignoring it keeps the bridge alive and lets that job time out.
if ((STATE get "drainingRpcFrame") == diag_frameNo) exitWith {};
STATE set ["drainingRpcFrame", diag_frameNo];

for "_slot" from 1 to 4 do {
    (["ai_bridge.poll", createHashMap] call EFUNC(main,callExtension)) params ["_ok", "_pollRes"];
    if (!_ok || {!(_pollRes isEqualType createHashMap)}) exitWith {};

    private _job = _pollRes get "job";
    if (isNil "_job" || {!(_job isEqualType createHashMap)}) exitWith {};

    private _reqId = _job getOrDefault ["request_id", ""];
    private _method = _job getOrDefault ["method", ""];
    private _params = _job getOrDefault ["params", createHashMap];
    if (!(_params isEqualType createHashMap)) then {
        _params = createHashMap;
    };

    private _execOk = true;
    private _resData = createHashMap;
    private _errStr = "";

    try {
        _resData = [_method, _params] call FUNC(executeRpc);
        if (isNil "_resData") then {
            _resData = createHashMap;
        };
    } catch {
        _execOk = false;
        _errStr = str _exception;
        _resData = createHashMap;
    };

    private _completeReq = createHashMapFromArray [
        ["request_id", _reqId],
        ["ok", _execOk],
        ["data", _resData]
    ];
    if (!_execOk) then {
        _completeReq set ["error", _errStr];
    };

    ["ai_bridge.complete", _completeReq] call EFUNC(main,callExtension);
};

STATE set ["drainingRpcFrame", -1];
