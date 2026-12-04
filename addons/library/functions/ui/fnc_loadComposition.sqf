#include "\z\tbd_3den_tools\addons\library\script_component.hpp"
#include "\z\tbd_3den_tools\addons\library\ui\idcs.hpp"
/*
    File: fnc_loadComposition.sqf
    Author: Darkforce
    Description:
        Reads the selected composition from SQLite and restores its entities
        into the active 3DEN mission.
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
if (_dataKey find "FOLDER:" == 0) exitWith {
    systemChat (localize LSTRING(SelFolder));
};
if (_dataKey == "") exitWith {};

(["read", _dataKey] call FUNC(database)) params ["_ok", "_strData"];
if (!_ok || {_strData == ""}) exitWith {
    systemChat (localize LSTRING(Err_Read));
};

if (_strData == "FOLDER") exitWith {
    systemChat (localize LSTRING(Err_FolderLoad));
};

private _data = [];
if (_strData select [0, 1] == "[") then {
    private _parsed = parseSimpleArray _strData;
    if (!isNil "_parsed" && {_parsed isEqualType []}) then {
        if (count _parsed >= 3 && {(_parsed select 0) isEqualTo "TBD_V2"}) then {
            _data = _parsed select 2;
        } else {
            _data = _parsed;
        };
    };
} else {
    systemChat (localize LSTRING(Msg_InvalidArray));
};

if (count _data == 0) exitWith {};

[_data, _dataKey] call EFUNC(cso,restoreObjects);
systemChat format [localize LSTRING(CompImported), _dataKey];
