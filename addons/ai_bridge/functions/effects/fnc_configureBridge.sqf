#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_configureBridge.sqf
    Author: Darkforce
    Description:
        Applies CBA Settings (enabled, loopback TCP port, optional webhook URL)
        to the native Rust AI Bridge server via ai_bridge.configure.
    Parameter(s): None
    Returns:
        HashMap: Bridge status snapshot, or empty HashMap if extension unavailable
*/

private _enabled = if (isNil QGVAR(enabled)) then { true } else { GVAR(enabled) };
private _portStr = if (isNil QGVAR(port)) then { "19833" } else { str GVAR(port) };
private _portNum = round (parseNumber _portStr);
if (_portNum < 1024 || {_portNum > 65535}) then {
    _portNum = 19833;
};

private _req = createHashMapFromArray [
    ["enabled", _enabled],
    ["port", _portNum]
];

if (!isNil QGVAR(webhookUrl) && {GVAR(webhookUrl) isEqualType ""} && {GVAR(webhookUrl) != ""}) then {
    _req set ["webhook_url", GVAR(webhookUrl)];
};

(["ai_bridge.configure", _req] call EFUNC(main,callExtension)) params ["_ok", "_data"];
if (!_ok || {!(_data isEqualType createHashMap)}) exitWith {
    createHashMap
};

_data
