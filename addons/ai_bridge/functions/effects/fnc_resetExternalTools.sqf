#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_resetExternalTools.sqf
    Author: Darkforce
    Description:
        Rebuilds the external tool registry from CfgTBDTools, dropping tools
        registered at runtime by the previous mission, and pushes it to Rust.
        Runs at preStart and at every preInit; runtime registrations of the new
        mission arrive afterwards through the tbd_3den_tools_registerTool event.
    Parameter(s): None
    Returns: None
*/

STATE set ["externalTools", createHashMap];
{
    _x params ["_name", "_description", "_schema", "_function", "_timeout", "_source"];
    [_name, _description, _schema, _function, _timeout, _source, false] call FUNC(registerExternalTool);
} forEach (call FUNC(collectToolConfigs));
call FUNC(syncExternalTools);
