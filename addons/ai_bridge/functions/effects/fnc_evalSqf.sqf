#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_evalSqf.sqf
    Author: Darkforce
    Description:
        Compiles and executes SQF code with Debug Console semantics ("local",
        "server", or "global") and returns a structured JSON-safe response.
    Parameter(s):
        _params (HashMap): {code: String, target: "local"|"server"|"global"}
    Returns:
        HashMap: EvalSqfResponse structure
*/

params [["_params", createHashMap, [createHashMap]]];

private _allowEval = if (isNil QGVAR(allowSqfEval)) then { true } else { GVAR(allowSqfEval) };
private _target = _params getOrDefault ["target", "local"];
private _codeStr = _params getOrDefault ["code", ""];

if (!_allowEval) exitWith {
    createHashMapFromArray [
        ["ok", false],
        ["target", _target],
        ["remote_dispatched", false],
        ["has_value", false],
        ["value", nil],
        ["value_str", ""],
        ["value_type", "NOTHING"],
        ["error", "SQF evaluation is disabled by CBA setting (allowSqfEval=false)"]
    ]
};

private _compiled = {};
private _compileErr = "";
try {
    _compiled = compile _codeStr;
} catch {
    _compileErr = str _exception;
};

if (_compileErr != "") exitWith {
    createHashMapFromArray [
        ["ok", false],
        ["target", _target],
        ["remote_dispatched", false],
        ["has_value", false],
        ["value", nil],
        ["value_str", ""],
        ["value_type", "NOTHING"],
        ["error", _compileErr]
    ]
};

if (_target == "global") exitWith {
    [[], _compiled] remoteExecCall ["call", 0];
    createHashMapFromArray [
        ["ok", true],
        ["target", "global"],
        ["remote_dispatched", true],
        ["has_value", false],
        ["value", nil],
        ["value_str", "<remote_dispatched:global>"],
        ["value_type", "NOTHING"]
    ]
};

if (_target == "server" && {!isServer}) exitWith {
    [[], _compiled] remoteExecCall ["call", 2];
    createHashMapFromArray [
        ["ok", true],
        ["target", "server"],
        ["remote_dispatched", true],
        ["has_value", false],
        ["value", nil],
        ["value_str", "<remote_dispatched:server>"],
        ["value_type", "NOTHING"]
    ]
};

private _ok = true;
private _errStr = "";
private _hasVal = false;
private _val = nil;
private _valStr = "<nil>";
private _valType = "NOTHING";

try {
    _val = call _compiled;
    if (!isNil "_val") then {
        _hasVal = true;
        _valStr = str _val;
        _valType = typeName _val;
    };
} catch {
    _ok = false;
    _errStr = str _exception;
};

private _out = createHashMapFromArray [
    ["ok", _ok],
    ["target", _target],
    ["remote_dispatched", false],
    ["has_value", _hasVal],
    ["value_str", _valStr],
    ["value_type", _valType]
];

if (!_ok) then {
    _out set ["error", _errStr];
    _out set ["value", nil];
} else {
    if (_hasVal) then {
        private _jsonSafe = false;
        try {
            private _probe = toJSON (createHashMapFromArray [["v", _val]]);
            if (_probe != "") then {
                _jsonSafe = true;
            };
        } catch {
            _jsonSafe = false;
        };
        if (_jsonSafe) then {
            _out set ["value", _val];
        } else {
            _out set ["value", _valStr];
        };
    } else {
        _out set ["value", nil];
    };
};

_out
