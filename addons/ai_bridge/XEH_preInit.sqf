#include "script_component.hpp"

ADDON = false;

PREP_RECOMPILE_START;
#include "XEH_PREP.hpp"
PREP_RECOMPILE_END;

#include "initSettings.inc.sqf"

call FUNC(initBridge);

// External mod tool SDK: each mission starts from the CfgTBDTools set; runtime tools are
// registered through these CBA events (all preInits run before any postInit, so external
// postInit registrations always find the handlers).
call FUNC(resetExternalTools);
["tbd_3den_tools_registerTool", {
    params [["_name", ""], ["_description", ""], ["_schema", ""], ["_handler", ""], ["_timeout", 10]];
    [_name, _description, _schema, _handler, _timeout, "runtime"] call FUNC(registerExternalTool);
}] call CBA_fnc_addEventHandler;
["tbd_3den_tools_unregisterTool", {
    params [["_name", ""]];
    [_name] call FUNC(unregisterExternalTool);
}] call CBA_fnc_addEventHandler;

if (is3DEN) then {
    call FUNC(init3DEN);
};

ADDON = true;
