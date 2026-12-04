#include "\z\tbd_3den_tools\addons\cso\script_component.hpp"
/*
    File: fnc_openHelpDialog.sqf
    Author: Darkforce
    Description:
        Displays the localized CSO quick-start guide modal in Eden.
    Parameter(s): None
    Returns: None
*/

disableSerialization;
private _display = findDisplay 313 createDisplay "RscDisplayEmpty";

private _w = 0.5;
private _h = 0.6;
private _x = (1.0 - _w) / 2;
private _y = (1.0 - _h) / 2;
private _txtH = 0.04;

private _bg = _display ctrlCreate ["RscText", -1];
_bg ctrlSetPosition [_x, _y, _w, _h];
_bg ctrlSetBackgroundColor [0.05, 0.05, 0.05, 0.95];
_bg ctrlCommit 0;

private _head = _display ctrlCreate ["RscText", -1];
_head ctrlSetPosition [_x, _y, _w, 0.06];
_head ctrlSetBackgroundColor [0.85, 0.55, 0, 1];
_head ctrlSetText (localize LSTRING(Help_Title));
_head ctrlSetFontHeight (_txtH * 1.2);
_head ctrlCommit 0;

private _text = _display ctrlCreate ["RscStructuredText", -1];
_text ctrlSetPosition [_x + 0.02, _y + 0.08, _w - 0.04, _h - 0.16];
_text ctrlSetBackgroundColor [0, 0, 0, 0];
_text ctrlSetText (localize LSTRING(Help_Content));
_text ctrlSetFontHeight _txtH;
_text ctrlCommit 0;

private _btnClose = _display ctrlCreate ["RscShortcutButton", 2];
_btnClose ctrlSetPosition [_x + (_w * 0.3), _y + _h - 0.07, _w * 0.4, 0.05];
_btnClose ctrlSetText (localize LSTRING(Btn_Close));
_btnClose ctrlAddEventHandler ["ButtonClick", {
    params ["_ctrl"];
    (ctrlParent _ctrl) closeDisplay 2;
}];
_btnClose ctrlCommit 0;
