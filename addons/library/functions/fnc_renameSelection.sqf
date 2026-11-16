#include "\z\tbd_3den_tools\addons\library\script_component.hpp"
#include "\z\tbd_3den_tools\addons\library\ui\idcs.hpp"
/*
    File: fnc_renameSelection.sqf
    Author: Darkforce
    Description:
        Renames the selected item or recursively renames all entries under the
        selected folder while preserving parent folder structure.
    Parameter(s):
        _display      (Display): Active TBD_Library_Dialog display
        _overrideName (String):  Optional explicit target leaf name
    Returns: None
*/

params [
    ["_display", displayNull, [displayNull]],
    ["_overrideName", "", [""]]
];

if (isNull _display) exitWith {};

private _ctrlTree = _display displayCtrl IDC_TBD_LIBRARY_TREE;
private _selPath = tvCurSel _ctrlTree;

if (count _selPath == 0) exitWith {
    systemChat (localize LSTRING(NoItemSel));
};

private _dataKey = _ctrlTree tvData _selPath;
private _isFolder = (_dataKey find "FOLDER:" == 0);
private _oldFullPath = if (_isFolder) then { _dataKey select [7] } else { _dataKey };

if (_oldFullPath == "") exitWith {
    systemChat (localize LSTRING(Msg_TargetNotFound));
};

private _newNameInput = if (_overrideName != "") then {
    _overrideName
} else {
    ctrlText (_display displayCtrl IDC_TBD_LIBRARY_INPUT_NAME)
};

if (_newNameInput == "") exitWith {
    systemChat (localize LSTRING(Msg_EnterCompName));
};

{
    _newNameInput = [_newNameInput, _x, "_"] call EFUNC(main,replaceString);
} forEach ["|", "~", "/", "\", "*", "?", "<", ">", ":", """"];

private _parentPath = "";
private _parts = _oldFullPath splitString "/\";
if (count _parts > 1) then {
    _parts deleteAt ((count _parts) - 1);
    _parentPath = _parts joinString "/";
};

private _newFullPath = if (_parentPath != "") then {
    _parentPath + "/" + _newNameInput
} else {
    _newNameInput
};

if (_newFullPath == _oldFullPath) exitWith {
    systemChat (localize LSTRING(Msg_NameUnchanged));
};

if (_isFolder) then {
    (["list"] call FUNC(database)) params ["_ok", "_paths"];
    if (!_ok) then { _paths = []; };

    private _movedCount = 0;
    private _failedCount = 0;

    {
        if (_x == _oldFullPath || {_x find (_oldFullPath + "/") == 0}) then {
            private _suffix = _x select [count _oldFullPath];
            private _newKey = _newFullPath + _suffix;
            if ([_x, _newKey] call FUNC(moveItem)) then {
                _movedCount = _movedCount + 1;
            } else {
                _failedCount = _failedCount + 1;
            };
        };
    } forEach _paths;

    if (_failedCount > 0) then {
        systemChat format [localize LSTRING(Msg_MovePartialWarn), _failedCount];
    };
    systemChat format [localize LSTRING(Msg_FolderRenamed), _oldFullPath, _newNameInput, _movedCount];
} else {
    if ([_oldFullPath, _newFullPath] call FUNC(moveItem)) then {
        systemChat format [localize LSTRING(Msg_Renamed), _oldFullPath, _newNameInput];
    } else {
        systemChat (localize LSTRING(Msg_RenameFailed));
    };
};

[_display] call FUNC(refreshTree);
(_display displayCtrl IDC_TBD_LIBRARY_INPUT_NAME) ctrlSetText "";
