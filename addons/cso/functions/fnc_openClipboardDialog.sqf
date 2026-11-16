#include "\z\tbd_3den_tools\addons\cso\script_component.hpp"
/*
    File: fnc_openClipboardDialog.sqf
    Author: Darkforce
    Description:
        Opens the CSO clipboard export settings dialog in Eden.
    Parameter(s): None
    Returns: None
*/

disableSerialization;
private _display = findDisplay 313 createDisplay "RscDisplayEmpty";
private _w = 0.5;
private _h = 0.35;
private _x = (1.0 - _w) / 2;
private _y = (1.0 - _h) / 2;
private _txtH = 0.05;

private _bg = _display ctrlCreate ["RscText", -1];
_bg ctrlSetPosition [_x, _y, _w, _h];
_bg ctrlSetBackgroundColor [0.05, 0.05, 0.05, 0.95];
_bg ctrlCommit 0;

private _title = _display ctrlCreate ["RscText", -1];
_title ctrlSetPosition [_x, _y, _w, 0.06];
_title ctrlSetBackgroundColor [0.85, 0.55, 0, 1];
_title ctrlSetText (localize LSTRING(Clipboard_Title));
_title ctrlSetFontHeight (_txtH * 1.2);
_title ctrlCommit 0;

private _label = _display ctrlCreate ["RscText", -1];
_label ctrlSetPosition [_x, _y + 0.08, _w, 0.05];
_label ctrlSetText (localize LSTRING(Clipboard_Label));
_label ctrlSetFontHeight _txtH;
_label ctrlCommit 0;

private _edit = _display ctrlCreate ["RscEdit", 100];
_edit ctrlSetPosition [_x + 0.05, _y + 0.14, _w - 0.1, 0.06];
_edit ctrlSetBackgroundColor [0, 0, 0, 1];
_edit ctrlSetText "CSO_Objects_01";
_edit ctrlSetFontHeight _txtH;
_edit ctrlCommit 0;

private _chk = _display ctrlCreate ["RscCheckbox", 101];
_chk ctrlSetPosition [_x + 0.05, _y + 0.21, 0.05, 0.05];
_chk ctrlCommit 0;

private _chkLabel = _display ctrlCreate ["RscText", -1];
_chkLabel ctrlSetPosition [_x + 0.11, _y + 0.21, _w - 0.15, 0.05];
_chkLabel ctrlSetText (localize LSTRING(Clipboard_RawOnly));
_chkLabel ctrlSetFontHeight _txtH;
_chkLabel ctrlCommit 0;

private _btn = _display ctrlCreate ["RscShortcutButton", -1];
_btn ctrlSetPosition [_x + 0.1, _y + 0.27, _w - 0.2, 0.06];
_btn ctrlSetText (localize LSTRING(Clipboard_CopyBtn));
_btn ctrlSetFontHeight _txtH;
_btn ctrlAddEventHandler ["ButtonClick", {
    params ["_ctrl"];
    private _dlg = ctrlParent _ctrl;
    private _varName = ctrlText (_dlg displayCtrl 100);
    private _rawOnly = cbChecked (_dlg displayCtrl 101);
    _dlg closeDisplay 1;
    [_varName, _rawOnly] call FUNC(exportClipboard);
}];
_btn ctrlCommit 0;

ctrlSetFocus _edit;
