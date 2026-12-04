#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_initBridge.sqf
    Author: Darkforce
    Description:
        Idempotent always-on AI Bridge initialization for all Arma 3 modes
        (Main Menu, 3DEN, MP Lobby, Briefing, and Live Mission). Ensures main
        IPC/scheduler hooks, component state, unique instanceId, RPC table,
        loopback bridge configuration, core RPC drain & context refresh systems,
        and an initial context push.
    Parameter(s): None
    Returns: None
*/

call (uiNamespace getVariable QEFUNC(main,init3DEN));

call FUNC(initState);

if ((STATE getOrDefault ["instanceId", ""]) == "") then {
    private _instId = format [
        "tbd_%1_%2",
        round (diag_tickTime * 1000),
        floor (random 1000000)
    ];
    STATE set ["instanceId", _instId];
};

call FUNC(registerRpcMethods);
["ai_bridge.wakeup", QUOTE(ADDON), QFUNC(drainPendingRpc)] call EFUNC(main,subscribe);
["main.editorDisplayReady", QUOTE(ADDON), QFUNC(bindEditorInput)] call EFUNC(main,subscribe);

call FUNC(configureBridge);

{
    _x call EFUNC(main,registerSystem);
} forEach [
    ["ai_bridge.rpc_drain", QFUNC(drainPendingRpc), 0.015],
    ["ai_bridge.context_refresh", QFUNC(pushContext), 0.5]
];

call FUNC(pushContext);
