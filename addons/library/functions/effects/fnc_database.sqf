#include "\z\tbd_3den_tools\addons\library\script_component.hpp"
/*
    File: fnc_database.sqf
    Author: Darkforce
    Description:
        Typed SQF wrapper around the db.* subsystem over EFUNC(main,callExtension).
    Parameter(s):
        _action (String): "list", "read", "write", or "delete"
        _path   (String): Composition path (unused for "list")
        _data   (String): Serialized composition payload (used for "write")
    Returns:
        Array: [_ok (Boolean), _value (Any), _errorMessage (String)]
            - "list":   _value is Array of String paths
            - "read":   _value is String composition payload
            - "write":  _value is HashMap {path, size}
            - "delete": _value is Boolean (deleted)
*/

params [
    ["_action", "", [""]],
    ["_path", "", [""]],
    ["_data", "", [""]]
];

switch (_action) do {
    case "list": {
        (["db.list", createHashMap] call EFUNC(main,callExtension)) params ["_ok", "_res", "_err"];
        if (!_ok || {!(_res isEqualType createHashMap)}) exitWith {
            private _msg = _err getOrDefault ["message", "db.list failed"];
            [false, [], _msg]
        };
        [true, _res getOrDefault ["paths", []], ""]
    };

    case "read": {
        private _req = createHashMapFromArray [["path", _path]];
        (["db.read", _req] call EFUNC(main,callExtension)) params ["_ok", "_res", "_err"];
        if (!_ok || {!(_res isEqualType createHashMap)}) exitWith {
            private _msg = _err getOrDefault ["message", "db.read failed"];
            [false, "", _msg]
        };
        [true, _res getOrDefault ["data", ""], ""]
    };

    case "write": {
        private _req = createHashMapFromArray [["path", _path], ["data", _data]];
        (["db.write", _req] call EFUNC(main,callExtension)) params ["_ok", "_res", "_err"];
        if (!_ok) exitWith {
            private _msg = _err getOrDefault ["message", "db.write failed"];
            [false, createHashMap, _msg]
        };
        [true, _res, ""]
    };

    case "delete": {
        private _req = createHashMapFromArray [["path", _path]];
        (["db.delete", _req] call EFUNC(main,callExtension)) params ["_ok", "_res", "_err"];
        if (!_ok || {!(_res isEqualType createHashMap)}) exitWith {
            private _msg = _err getOrDefault ["message", "db.delete failed"];
            [false, false, _msg]
        };
        [true, _res getOrDefault ["deleted", false], ""]
    };

    default {
        [false, nil, format ["Unsupported database action '%1'", _action]]
    };
}
