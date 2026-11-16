#include "\z\tbd_3den_tools\addons\main\script_component.hpp"
/*
    File: fnc_handleCallback.sqf
    Author: Darkforce
    Description:
        Parses inbound JSON CallbackEnvelope messages emitted by the native
        extension via ExtensionCallback and dispatches them to any registered
        SQF topic listener stored in uiNamespace.
    Parameter(s):
        _function (String): Callback function tag from the extension
        _rawData  (String): Serialized CallbackEnvelope JSON
    Returns: None
*/

params [
    ["_function", "", [""]],
    ["_rawData", "", [""]]
];

if (_rawData == "") exitWith {};

private _envelope = fromJSON _rawData;
if (isNil "_envelope" || {!(_envelope isEqualType createHashMap)}) exitWith {
    diag_log text format ["[TBD 3den Tools] Invalid ExtensionCallback JSON (%1): %2", _function, _rawData];
};

private _event = _envelope getOrDefault ["event", ""];
if (_event == "") exitWith {};

private _registry = uiNamespace getVariable [QGVAR(callbackHandlers), createHashMap];
private _handler = _registry get _event;
if (!isNil "_handler" && {_handler isEqualType {}}) then {
    private _data = _envelope get "data";
    private _requestId = _envelope getOrDefault ["request_id", ""];
    [_data, _requestId, _event] call _handler;
};
