#include "\z\tbd_3den_tools\addons\library\script_component.hpp"
#include "\z\tbd_3den_tools\addons\library\ui\idcs.hpp"
/*
    File: fnc_saveComposition.sqf
    Author: Darkforce
    Description:
        Validates the composition name, resolves any selected parent folder,
        prompts for overwrite confirmation if needed, and commits the save.
    Parameter(s):
        _display (Display): Active TBD_Library_Dialog display
    Returns: None
*/

params [["_display", displayNull, [displayNull]]];
if (isNull _display) exitWith {};

private _ctrlEdit = _display displayCtrl IDC_TBD_LIBRARY_INPUT_NAME;
private _name = ctrlText _ctrlEdit;

if (_name == "") exitWith {
    systemChat (localize LSTRING(Msg_EnterCompName));
};

{
    _name = [_name, _x, "_"] call EFUNC(main,replaceString);
} forEach ["|", "~", "*", "?", "<", ">", ":", """"];
_ctrlEdit ctrlSetText _name;

private _ctrlTree = _display displayCtrl IDC_TBD_LIBRARY_TREE;
private _selPath = tvCurSel _ctrlTree;
private _folderPrefix = "";

if (count _selPath > 0) then {
    private _data = _ctrlTree tvData _selPath;
    if (_data find "FOLDER:" == 0) then {
        _folderPrefix = _data select [7];
    } else {
        if (count _selPath > 1) then {
            private _parentPath = +_selPath;
            _parentPath deleteAt ((count _parentPath) - 1);
            private _pData = _ctrlTree tvData _parentPath;
            if (_pData find "FOLDER:" == 0) then {
                _folderPrefix = _pData select [7];
            };
        };
    };
};

private _finalName = if (_folderPrefix != "") then { _folderPrefix + "/" + _name } else { _name };

(["read", _finalName] call FUNC(database)) params ["_exists"];

if (_exists) then {
    [_display, _finalName] spawn {
        params ["_dlg", "_targetPath"];
        private _confirmed = [
            format [localize LSTRING(Confirm_Overwrite_Body), _targetPath],
            localize LSTRING(Confirm_Overwrite_Title),
            localize LSTRING(Btn_Yes),
            localize LSTRING(Btn_No),
            _dlg
        ] call BIS_fnc_guiMessage;
        if (_confirmed) then {
            [_dlg, _targetPath] call FUNC(commitSave);
        };
    };
} else {
    [_display, _finalName] call FUNC(commitSave);
};
