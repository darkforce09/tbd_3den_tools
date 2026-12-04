#include "\z\tbd_3den_tools\addons\library\script_component.hpp"
/*
    File: fnc_createFolder.sqf
    Author: Darkforce
    Description:
        Creates a new unique empty folder placeholder in SQLite and refreshes
        the composition tree.
    Parameter(s):
        _display (Display): Active TBD_Library_Dialog display
    Returns: None
*/

params [["_display", displayNull, [displayNull]]];
if (isNull _display) exitWith {};

(["list"] call FUNC(database)) params ["_ok", "_paths"];
if (!_ok) then { _paths = []; };

private _baseName = "New Folder";
private _finalName = _baseName;
private _counter = 1;

private _fnc_folderExists = {
    params ["_candidate", "_allPaths"];
    private _prefix = _candidate + "/";
    (_allPaths findIf { _x == _candidate || {_x find _prefix == 0} }) != -1
};

while { [_finalName, _paths] call _fnc_folderExists } do {
    _finalName = format ["%1 %2", _baseName, _counter];
    _counter = _counter + 1;
};

private _placeholderKey = format ["%1/(Empty)", _finalName];
(["write", _placeholderKey, "FOLDER"] call FUNC(database)) params ["_writeOk", "", "_errMsg"];
if (!_writeOk) exitWith {
    systemChat format ["Error: %1", _errMsg];
    diag_log text format ["[TBD 3den Tools] Folder creation failed: %1", _errMsg];
};

[_display] call FUNC(refreshTree);
systemChat format [localize LSTRING(Msg_FolderCreated), _finalName];
