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

// Resolve exact cursor coordinates and hovered entity (preferring right-click snapshot if fresh).
private _cursorAsl = [0, 0, 0];
private _mapOpen = false;
private _hoverInfo = nil;

private _rcSnap = uiNamespace getVariable QGVAR(lastRightClick);
if (!isNil "_rcSnap" && {_rcSnap isEqualType []} && {count _rcSnap >= 4} && {(diag_tickTime - (_rcSnap select 3)) <= 4.0}) then {
    _rcSnap params ["_menuData", "_clickAsl", "_wasMapOpen"];
    _cursorAsl = _clickAsl;
    _mapOpen = _wasMapOpen;

    private _hovEnt = _menuData param [1, objNull];
    if (_hovEnt isEqualType objNull && {!isNull _hovEnt}) then {
        private _hp = getPosASL _hovEnt;
        _hoverInfo = createHashMapFromArray [
            ["entity_type", ["object", "trigger"] select (_hovEnt isKindOf "EmptyDetector")],
            ["id", get3DENEntityID _hovEnt],
            ["class_name", typeOf _hovEnt],
            ["name", (_hovEnt get3DENAttribute "Name") param [0, ""]],
            ["pos_xy_asl", [
                (round ((_hp select 0) * 100)) / 100,
                (round ((_hp select 1) * 100)) / 100,
                (round ((_hp select 2) * 100)) / 100
            ]],
            ["dir_deg", (round ((getDir _hovEnt) * 10)) / 10]
        ];
    } else {
        if (_hovEnt isEqualType grpNull && {!isNull _hovEnt}) then {
            private _ldr = leader _hovEnt;
            private _lp = if (!isNull _ldr) then { getPosASL _ldr } else { _cursorAsl };
            _hoverInfo = createHashMapFromArray [
                ["entity_type", "group"],
                ["id", get3DENEntityID _hovEnt],
                ["name", groupId _hovEnt],
                ["pos_xy_asl", [
                    (round ((_lp select 0) * 100)) / 100,
                    (round ((_lp select 1) * 100)) / 100,
                    (round ((_lp select 2) * 100)) / 100
                ]],
                ["unit_count", count (units _hovEnt)]
            ];
        } else {
            if (_hovEnt isEqualType "" && {_hovEnt != ""}) then {
                private _mp = getMarkerPos _hovEnt;
                _hoverInfo = createHashMapFromArray [
                    ["entity_type", "marker"],
                    ["id", get3DENEntityID _hovEnt],
                    ["class_name", markerType _hovEnt],
                    ["name", markerText _hovEnt],
                    ["pos_xy_asl", [_mp select 0, _mp select 1, getTerrainHeightASL [_mp select 0, _mp select 1]]]
                ];
            };
        };
    };
} else {
    private _mapCtrl = _parentDisp displayCtrl 51;
    _mapOpen = !isNull _mapCtrl && {ctrlShown _mapCtrl};
    if (_mapOpen) then {
        private _w2 = _mapCtrl ctrlMapScreenToWorld getMousePosition;
        private _wx = _w2 param [0, 0];
        private _wy = _w2 param [1, 0];
        _cursorAsl = [_wx, _wy, getTerrainHeightASL [_wx, _wy]];
    } else {
        _cursorAsl = AGLToASL (screenToWorld getMousePosition);
    };

    private _mOver = get3DENMouseOver;
    if (count _mOver >= 2) then {
        _mOver params ["_moType", "_moEnt"];
        if (_moType == "Object" && {_moEnt isEqualType objNull} && {!isNull _moEnt}) then {
            private _hp = getPosASL _moEnt;
            _hoverInfo = createHashMapFromArray [
                ["entity_type", "object"],
                ["id", get3DENEntityID _moEnt],
                ["class_name", typeOf _moEnt],
                ["name", (_moEnt get3DENAttribute "Name") param [0, ""]],
                ["pos_xy_asl", [
                    (round ((_hp select 0) * 100)) / 100,
                    (round ((_hp select 1) * 100)) / 100,
                    (round ((_hp select 2) * 100)) / 100
                ]],
                ["dir_deg", (round ((getDir _moEnt) * 10)) / 10]
            ];
        };
    };
};

private _cx = _cursorAsl select 0;
private _cy = _cursorAsl select 1;
private _cz = _cursorAsl select 2;
private _nrm = surfaceNormal [_cx, _cy];
private _slopeDeg = (round ((acos ((_nrm param [2, 1]) max -1 min 1)) * 10)) / 10;

private _snapBundle = createHashMapFromArray [
    ["pos_xy_asl", [
        (round (_cx * 100)) / 100,
        (round (_cy * 100)) / 100,
        (round (_cz * 100)) / 100
    ]],
    ["slope_deg", _slopeDeg],
    ["surface_type", surfaceType [_cx, _cy]],
    ["map_open", _mapOpen]
];
if (!isNil "_hoverInfo") then {
    _snapBundle set ["hovered_entity", _hoverInfo];
};
uiNamespace setVariable [QGVAR(askDialogCursor), _snapBundle];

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
uiNamespace setVariable [QGVAR(askDialogPreset), _presetTag];

(_dlg displayCtrl IDC_TBD_AI_ASK_BTN_SEND) ctrlAddEventHandler ["ButtonClick", {
    params ["_btn"];
    private _d = ctrlParent _btn;
    private _txt = ctrlText (_d displayCtrl IDC_TBD_AI_ASK_INPUT);
    private _pTag = uiNamespace getVariable [QGVAR(askDialogPreset), "custom"];
    closeDialog 1;
    [_txt, "active", _pTag] call FUNC(sendAskEvent);
}];

(_dlg displayCtrl IDC_TBD_AI_ASK_BTN_NEW) ctrlAddEventHandler ["ButtonClick", {
    params ["_btn"];
    private _d = ctrlParent _btn;
    private _txt = ctrlText (_d displayCtrl IDC_TBD_AI_ASK_INPUT);
    private _pTag = uiNamespace getVariable [QGVAR(askDialogPreset), "custom"];
    closeDialog 1;
    [_txt, "new", _pTag] call FUNC(sendAskEvent);
}];

_inputCtrl ctrlAddEventHandler ["KeyDown", {
    params ["_ctrl", "_key", "_shift"];
    if (_key in [28, 156]) exitWith {
        private _txt = ctrlText _ctrl;
        private _target = ["active", "new"] select _shift;
        private _pTag = uiNamespace getVariable [QGVAR(askDialogPreset), "custom"];
        closeDialog 1;
        [_txt, _target, _pTag] call FUNC(sendAskEvent);
        true
    };
    false
}];
