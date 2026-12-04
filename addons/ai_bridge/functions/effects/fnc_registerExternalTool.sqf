#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_registerExternalTool.sqf
    Author: Darkforce
    Description:
        Validates and stores one external mod AI tool in the externalTools
        registry, then (unless disabled) pushes the full set to Rust. Invalid
        tools are reported in the RPT and skipped; a name already registered
        is replaced with a warning (last registration wins).
    Parameter(s):
        _name        (String):         Tool name, lowercased; ^[a-z0-9_]{1,48}$, exposed as ext_<name>
        _description (String):         Description shown to AI clients
        _schema      (String|HashMap): JSON Schema of the arguments; "" means no arguments
        _handler     (String|Code):    Function variable name or code, called as [_args]
        _timeout     (Number):         Handler timeout in seconds, clamped to 1..25 (default 10)
        _source      (String):         Origin shown in tool listings (default "runtime")
        _sync        (Boolean):        Push the registry to Rust afterwards (default true)
    Returns:
        Boolean: true when the tool was stored
*/

params [
    ["_name", "", [""]],
    ["_description", "", [""]],
    ["_schema", "", ["", createHashMap]],
    ["_handler", "", ["", {}]],
    ["_timeout", 10, [0]],
    ["_source", "runtime", [""]],
    ["_sync", true, [true]]
];

_name = toLower _name;
private _fail = {
    diag_log text format ["[TBD 3den Tools] External tool '%1' (%2) rejected: %3", _name, _source, _this];
    false
};

if (_name == "" || {count _name > 48} || {(_name splitString "abcdefghijklmnopqrstuvwxyz0123456789_") isNotEqualTo []}) exitWith {
    "name must match ^[a-z0-9_]{1,48}$" call _fail
};
if (_description == "") exitWith {"description is empty" call _fail};
if (_handler isEqualTo "") exitWith {"no handler function" call _fail};

if (_schema isEqualType "") then {
    _schema = if (_schema == "") then {
        createHashMapFromArray [["type", "object"], ["properties", createHashMap]]
    } else {
        fromJSON _schema
    };
};
if (isNil "_schema" || {!(_schema isEqualType createHashMap)} || {(_schema getOrDefault ["type", ""]) isNotEqualTo "object"}) exitWith {
    "input schema must be a JSON object with ""type"": ""object""" call _fail
};

private _registry = STATE get "externalTools";
if (_name in _registry) then {
    diag_log text format ["[TBD 3den Tools] External tool '%1' from %2 replaces the one from %3", _name, _source, (_registry get _name) select 4];
};
_registry set [_name, [_description, _schema, _handler, round ((_timeout max 1) min 25), _source]];

if (_sync) then {
    call FUNC(syncExternalTools);
};
true
