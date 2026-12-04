#include "\z\tbd_3den_tools\addons\main\script_component.hpp"
/*
    File: fnc_init3DEN.sqf
    Author: Darkforce
    Description:
        Idempotent 3DEN lifecycle entry (Cfg3DEN init/terrain/mission events and
        postInit). Mirrors precompiled functions into missionNamespace, ensures the
        main state, attaches the ExtensionCallback listener and, inside the editor,
        the frame hooks. Component init3DEN handlers call this first.
    Parameter(s): None
    Returns: None
*/

// Empty 3DEN scenarios can start without the CBA-cached functions in missionNamespace, where
// mission event handlers and FUNC() resolve them; copy them over from uiNamespace.
if (isNil { missionNamespace getVariable QFUNC(runSystems) }) then {
    {
        if ((_x select [0, 15]) == "tbd_3den_tools_") then {
            private _val = uiNamespace getVariable _x;
            if (!isNil "_val" && {_val isEqualType {}}) then {
                missionNamespace setVariable [_x, _val];
            };
        };
    } forEach (allVariables uiNamespace);
};

call FUNC(initState);
call FUNC(registerCallbackHandler);

if (is3DEN) then {
    call FUNC(attachFrameHooks);
};
