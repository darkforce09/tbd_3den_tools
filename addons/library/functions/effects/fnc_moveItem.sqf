#include "\z\tbd_3den_tools\addons\library\script_component.hpp"
/*
    File: fnc_moveItem.sqf
    Author: Darkforce
    Description:
        Copies a library entry from _oldKey to _newKey and removes _oldKey only
        after the new entry has been written cleanly.
    Parameter(s):
        _oldKey (String): Existing path
        _newKey (String): Destination path
    Returns:
        Boolean: True if moved cleanly, false otherwise
*/

params [
    ["_oldKey", "", [""]],
    ["_newKey", "", [""]]
];

(["read", _oldKey] call FUNC(database)) params ["_readOk", "_data", "_readErr"];
if (!_readOk || {_data == ""}) exitWith {
    diag_log text format ["[TBD 3den Tools] Move read failed for '%1': %2", _oldKey, _readErr];
    false
};

(["write", _newKey, _data] call FUNC(database)) params ["_writeOk", "", "_writeErr"];
if (!_writeOk) exitWith {
    diag_log text format ["[TBD 3den Tools] Move write failed for '%1': %2", _newKey, _writeErr];
    false
};

["delete", _oldKey] call FUNC(database);
true
