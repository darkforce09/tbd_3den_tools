#include "script_component.hpp"
/*
    File: XEH_postInit.sqf
    Author: Darkforce
    Description:
        Runs via Extended_PostInit_EventHandlers. When inside the Eden Editor
        (is3DEN), attaches the ExtensionCallback listener and verifies the
        native extension responds.
    Parameter(s): None
    Returns: None
*/

if (!is3DEN) exitWith {};

call FUNC(registerCallbackHandler);

systemChat "------------------------------------------------";
systemChat (localize LSTRING(Init_Banner));

(["core.ping", createHashMap] call FUNC(callExtension)) params ["_ok", "_data"];

if (_ok && {_data isEqualType createHashMap}) then {
    private _ver = _data getOrDefault ["extension_version", "?"];
    private _schema = _data getOrDefault ["database_schema_version", 0];
    systemChat format [localize LSTRING(Init_Loaded), _ver, _schema];
} else {
    systemChat (localize LSTRING(Init_Failed));
};

systemChat "------------------------------------------------";
