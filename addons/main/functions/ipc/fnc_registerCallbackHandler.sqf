#include "\z\tbd_3den_tools\addons\main\script_component.hpp"
/*
    File: fnc_registerCallbackHandler.sqf
    Author: Darkforce
    Description:
        Ensures the ExtensionCallback mission event handler is attached for the
        current mission/editor session so asynchronous events pushed from Rust
        are routed to fn_handleCallback.
    Parameter(s): None
    Returns: None
*/

private _existingId = missionNamespace getVariable [QGVAR(callbackEhId), -1];
if (_existingId >= 0) then {
    removeMissionEventHandler ["ExtensionCallback", _existingId];
};

private _ehId = addMissionEventHandler ["ExtensionCallback", {
    params ["_name", "_function", "_data"];
    if (_name == EXTENSION_NAME) then {
        [_function, _data] call FUNC(handleCallback);
    };
}];

missionNamespace setVariable [QGVAR(callbackEhId), _ehId];
