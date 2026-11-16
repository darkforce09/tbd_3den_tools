#include "\z\tbd_3den_tools\addons\library\script_component.hpp"
#include "\z\tbd_3den_tools\addons\library\ui\idcs.hpp"
/*
    File: fnc_deleteSelection.sqf
    Author: Darkforce
    Description:
        Deletes the selected composition or folder subtree from SQLite.
    Parameter(s):
        _display (Display): Active TBD_Library_Dialog display
    Returns: None
*/

params [["_display", displayNull, [displayNull]]];
if (isNull _display) exitWith {};

private _ctrlTree = _display displayCtrl IDC_TBD_LIBRARY_TREE;
private _selPath = tvCurSel _ctrlTree;

if (count _selPath == 0) exitWith {
    systemChat (localize LSTRING(NoItemSel));
};

private _dataKey = _ctrlTree tvData _selPath;

if (_dataKey find "FOLDER:" == 0) then {
    private _folderPath = _dataKey select [7];
    (["list"] call FUNC(database)) params ["_ok", "_paths"];
    if (!_ok) then { _paths = []; };

    private _deletedCount = 0;
    {
        if (_x == _folderPath || {_x find (_folderPath + "/") == 0}) then {
            (["delete", _x] call FUNC(database)) params ["_delOk"];
            if (_delOk) then { _deletedCount = _deletedCount + 1; };
        };
    } forEach _paths;

    [_display] call FUNC(refreshTree);
    systemChat format [localize LSTRING(Msg_FolderDeleted), _folderPath, _deletedCount];
} else {
    (["delete", _dataKey] call FUNC(database)) params ["_ok", "", "_errMsg"];
    if (!_ok) exitWith {
        systemChat format ["Error: %1", _errMsg];
        diag_log text format ["[TBD 3den Tools] Delete failed for '%1': %2", _dataKey, _errMsg];
    };
    [_display] call FUNC(refreshTree);
    systemChat (localize LSTRING(ItemDeleted));
};
