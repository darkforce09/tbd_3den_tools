#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
#include "\z\tbd_3den_tools\addons\ai_bridge\ui\idcs.hpp"
/*
    File: fnc_openAskDialog.sqf
    Author: Darkforce
    Description:
        Opens the Ask AI tactical prompt dialog (from Right-Click -> Ask AI,
        TBD Tools menu, or Ctrl+Shift+A), capturing exact cursor terrain
        coordinates and hovered 3DEN entity metadata.
    Parameter(s):
        _defaultPrompt (String):  Optional pre-filled prompt text
        _setFocus400   (Boolean): When true, also sets a 400m x 400m AI Focus Zone at cursor
    Returns: None
*/

params [
    ["_defaultPrompt", "", [""]],
    ["_setFocus400", false, [false]]
];

disableSerialization;
private _parentDisp = findDisplay 313;
if (isNull _parentDisp) exitWith {};

private _snapBundle = [true] call FUNC(collectCursorSnapshot);
private _hoverInfo = _snapBundle get "hovered_entity";
(_snapBundle get "pos_xy_asl") params ["_cx", "_cy", "_cz"];
private _slopeDeg = _snapBundle get "slope_deg";
STATE set ["askDialogCursor", _snapBundle];

if (_setFocus400) then {
    [[_cx, _cy], 200, 200, 0, [], true, "context_menu"] call FUNC(setFocusZone);
};

private _dlg = _parentDisp createDisplay "TBD_AI_Ask_Dialog";
if (isNull _dlg) exitWith {};

private _tgtLabel = if (!isNil "_hoverInfo") then {
    private _cn = _hoverInfo getOrDefault ["class_name", ""];
    private _nm = _hoverInfo getOrDefault ["name", ""];
    if (_nm != "") then { format ["%1 (%2)", _nm, _cn] } else { _cn }
} else {
    surfaceType [_cx, _cy]
};
private _selCnt = count (get3DENSelected "object") + count (get3DENSelected "group") + count (get3DENSelected "marker");

private _ctxLabel = _dlg displayCtrl IDC_TBD_AI_ASK_CONTEXT;
_ctxLabel ctrlSetText format [
    localize LSTRING(Dialog_ContextFmt),
    round _cx,
    round _cy,
    round _cz,
    _slopeDeg,
    _tgtLabel,
    _selCnt
];

private _inputCtrl = _dlg displayCtrl IDC_TBD_AI_ASK_INPUT;
_inputCtrl ctrlSetText _defaultPrompt;
ctrlSetFocus _inputCtrl;

private _presetTag = ["custom", "focus_zone"] select _setFocus400;
STATE set ["askDialogPreset", _presetTag];

(_dlg displayCtrl IDC_TBD_AI_ASK_BTN_SEND) ctrlAddEventHandler ["ButtonClick", {
    params ["_btn"];
    private _d = ctrlParent _btn;
    private _txt = ctrlText (_d displayCtrl IDC_TBD_AI_ASK_INPUT);
    private _pTag = STATE getOrDefault ["askDialogPreset", "custom"];
    closeDialog 1;
    [_txt, "active", _pTag] call FUNC(sendAskEvent);
}];

(_dlg displayCtrl IDC_TBD_AI_ASK_BTN_NEW) ctrlAddEventHandler ["ButtonClick", {
    params ["_btn"];
    private _d = ctrlParent _btn;
    private _txt = ctrlText (_d displayCtrl IDC_TBD_AI_ASK_INPUT);
    private _pTag = STATE getOrDefault ["askDialogPreset", "custom"];
    closeDialog 1;
    [_txt, "new", _pTag] call FUNC(sendAskEvent);
}];

_inputCtrl ctrlAddEventHandler ["KeyDown", {
    params ["_ctrl", "_key", "_shift"];
    if (_key in [28, 156]) exitWith {
        private _txt = ctrlText _ctrl;
        private _target = ["active", "new"] select _shift;
        private _pTag = STATE getOrDefault ["askDialogPreset", "custom"];
        closeDialog 1;
        [_txt, _target, _pTag] call FUNC(sendAskEvent);
        true
    };
    false
}];
