#include "\z\tbd_3den_tools\addons\cso\script_component.hpp"
/*
    File: fnc_openDeleteDialog.sqf
    Author: Darkforce
    Description:
        Opens a confirmation dialog before deleting all objects marked with
        "CSObject" from the active 3DEN mission.
    Parameter(s): None
    Returns: None
*/

private _objectsToDelete = call FUNC(collectSimpleObjects);
private _count = count _objectsToDelete;

if (_count == 0) exitWith {
    systemChat (localize LSTRING(Warn_NoObjects));
    playSound "FD_CP_Not_Clear_F";
};

disableSerialization;
private _display = findDisplay 313 createDisplay "RscDisplayEmpty";
private _w = 0.4;
private _h = 0.25;
private _x = (1.0 - _w) / 2;
private _y = (1.0 - _h) / 2;
private _txtH = 0.05;

private _bg = _display ctrlCreate ["RscText", -1];
_bg ctrlSetPosition [_x, _y, _w, _h];
_bg ctrlSetBackgroundColor [0.05, 0.05, 0.05, 0.95];
_bg ctrlCommit 0;

private _head = _display ctrlCreate ["RscText", -1];
_head ctrlSetPosition [_x, _y, _w, 0.06];
_head ctrlSetBackgroundColor [0.85, 0.2, 0, 1];
_head ctrlSetText (localize LSTRING(Delete_Title));
_head ctrlSetFontHeight (_txtH * 1.2);
_head ctrlCommit 0;

private _text = _display ctrlCreate ["RscText", -1];
_text ctrlSetPosition [_x + 0.02, _y + 0.08, _w - 0.04, 0.08];
_text ctrlSetText format [localize LSTRING(Delete_Prompt), _count];
_text ctrlSetFontHeight _txtH;
_text ctrlCommit 0;

uiNamespace setVariable [QGVAR(pendingDeleteObjects), _objectsToDelete];

private _btnDel = _display ctrlCreate ["RscShortcutButton", -1];
_btnDel ctrlSetPosition [_x + 0.02, _y + 0.17, _w * 0.45, 0.06];
_btnDel ctrlSetText (localize LSTRING(Btn_Delete));
_btnDel ctrlSetFontHeight _txtH;
_btnDel ctrlAddEventHandler ["ButtonClick", {
    params ["_ctrl"];
    private _dlg = ctrlParent _ctrl;
    private _list = uiNamespace getVariable [QGVAR(pendingDeleteObjects), []];
    uiNamespace setVariable [QGVAR(pendingDeleteObjects), nil];
    [_list] call FUNC(deleteMarkedObjects);
    _dlg closeDisplay 1;
}];
_btnDel ctrlCommit 0;

private _btnCancel = _display ctrlCreate ["RscShortcutButton", -1];
_btnCancel ctrlSetPosition [_x + (_w * 0.53), _y + 0.17, _w * 0.45, 0.06];
_btnCancel ctrlSetText (localize LSTRING(Btn_Cancel));
_btnCancel ctrlSetFontHeight _txtH;
_btnCancel ctrlAddEventHandler ["ButtonClick", {
    params ["_ctrl"];
    uiNamespace setVariable [QGVAR(pendingDeleteObjects), nil];
    (ctrlParent _ctrl) closeDisplay 1;
}];
_btnCancel ctrlCommit 0;

ctrlSetFocus _btnCancel;
