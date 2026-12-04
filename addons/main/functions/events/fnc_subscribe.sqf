#include "\z\tbd_3den_tools\addons\main\script_component.hpp"
/*
    File: fnc_subscribe.sqf
    Author: Darkforce
    Description:
        Subscribes a function (by name) to a local event. Keyed by subscriber so
        repeated 3DEN initialization replaces instead of duplicating handlers.
        Extension callbacks are published under their CallbackEnvelope event name.
    Parameter(s):
        _event         (String): Event name (e.g. "ai_bridge.wakeup")
        _subscriberKey (String): Stable subscriber identity (usually the component)
        _fncName       (String): Function variable name, resolved on every publish
    Returns: None
*/

params [
    ["_event", "", [""]],
    ["_subscriberKey", "", [""]],
    ["_fncName", "", [""]]
];

if (_event == "" || {_subscriberKey == ""}) exitWith {};

((STATE get "eventHandlers") getOrDefaultCall [_event, {createHashMap}, true]) set [_subscriberKey, _fncName];
