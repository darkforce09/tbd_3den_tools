#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_tickDisplayBridge.sqf
    Author: Darkforce
    Description:
        Per-frame UI bridge tick fired by the hidden map control that
        attachDisplayBridge adds to every bridged display. Outside a mission
        (main menu, options, server browser) missionNamespace starts without
        the mod's functions, so they are copied over from uiNamespace via
        main's init3DEN before draining. Then drains pending Rust -> SQF RPCs
        (drainPendingRpc deduplicates per frame when several displays are
        open) and pushes the context snapshot every 0.5 s.
    Parameter(s): None
    Returns: None
*/

if (isNil QFUNC(drainPendingRpc)) then {
    call (uiNamespace getVariable QEFUNC(main,init3DEN));
};

call FUNC(drainPendingRpc);

if ((diag_tickTime - (STATE getOrDefault ["uiContextPushedAt", -1])) >= 0.5) then {
    STATE set ["uiContextPushedAt", diag_tickTime];
    call FUNC(pushContext);
};
