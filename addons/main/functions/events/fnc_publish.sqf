#include "\z\tbd_3den_tools\addons\main\script_component.hpp"
/*
    File: fnc_publish.sqf
    Author: Darkforce
    Description:
        Synchronously calls every subscriber of a local event with the given
        arguments. Subscribers are resolved by function name at call time.
    Parameter(s):
        _event (String): Event name
        _args  (Array):  Arguments passed to each subscriber
    Returns: None
*/

params [
    ["_event", "", [""]],
    ["_args", [], [[]]]
];

{
    _args call RESOLVE_FNC(_y);
} forEach ((STATE get "eventHandlers") getOrDefault [_event, createHashMap]);
