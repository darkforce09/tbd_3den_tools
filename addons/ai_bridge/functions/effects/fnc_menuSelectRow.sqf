#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_menuSelectRow.sqf
    Author: Darkforce
    Description:
        RPC menu_select_row: selects a row of the server browser session list
        (CA_ValueSessions) and verifies the selection.
    Parameter(s):
        _params (HashMap): {idd, row_index}
    Returns:
        HashMap: {ok, status, message}
*/

disableSerialization;
params [["_params", createHashMap, [createHashMap]]];

private _display = findDisplay (_params getOrDefault ["idd", 8]);
private _row = round (_params getOrDefault ["row_index", -1]);
private _list = [_display, -1, "CA_ValueSessions"] call FUNC(findControl);
if (isNull _list) exitWith {
    createHashMapFromArray [["ok", false], ["status", "not_found"], ["message", "Server session list is not open"]]
};
if (_row < 0 || {_row >= lbSize _list}) exitWith {
    createHashMapFromArray [["ok", false], ["status", "not_found"], ["message", format ["Row %1 is outside 0..%2", _row, (lbSize _list) - 1]]]
};

_list lbSetCurSel _row;
private _ok = (lbCurSel _list) == _row;
createHashMapFromArray [
    ["ok", _ok],
    ["status", ["not_selected", "selected"] select _ok],
    ["message", format ["Row %1: %2", _row, _list lbText _row]]
]
