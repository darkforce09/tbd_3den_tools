#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_bindEditorInput.sqf
    Author: Darkforce
    Description:
        Subscriber of "main.editorDisplayReady" (published once per Display3DEN
        instance): binds Ctrl+Shift+A (Ask AI), and the Alt+Click viewshed /
        Alt+Drag sightline / Alt+Shift+Drag focus zone mouse gestures on the 3D
        MouseArea (IDC 52), the 2D map (IDC 51), and a display-level safety
        MouseButtonUp.
    Parameter(s):
        _disp (Display): Display3DEN (313)
    Returns: None
*/

params [["_disp", displayNull, [displayNull]]];

disableSerialization;
if (isNull _disp) exitWith {};

// Ctrl + Shift + A (DIK_A = 30) opens the Ask AI tactical dialog from anywhere in 3DEN.
_disp displayAddEventHandler ["KeyDown", {
    params ["_display", "_key", "_shift", "_ctrl", "_alt"];
    private _unusedDisp = _display;
    _unusedDisp = nil;
    if (_key == 30 && {_ctrl} && {_shift} && {!_alt}) exitWith {
        ["", false] call FUNC(openAskDialog);
        true
    };
    false
}];

// Safety MouseButtonUp on Display3DEN in case user releases LMB outside IDC 52 after starting a 3D drag.
_disp displayAddEventHandler ["MouseButtonUp", {
    params ["_display", "_button", "_xPos", "_yPos", "_shift", "_ctrl", "_alt"];
    private _mapCtrl = _display displayCtrl 51;
    if (!isNull _mapCtrl && {ctrlShown _mapCtrl}) exitWith { false };
    ["up3d", _display, _button, _xPos, _yPos, _shift, _ctrl, _alt] call FUNC(probeMouseHandler)
}];

// 3D Viewport MouseArea (IDC 52): Alt+Click (viewshed) / Alt+Drag (3D LOS) / Alt+Shift+Drag (focus zone).
private _mouseArea = _disp displayCtrl 52;
if (!isNull _mouseArea) then {
    _mouseArea ctrlAddEventHandler ["MouseButtonDown", {
        params ["_ctrl", "_button", "_xPos", "_yPos", "_shift", "_ctrlKey", "_alt"];
        private _mapCtrl = (ctrlParent _ctrl) displayCtrl 51;
        if (!isNull _mapCtrl && {ctrlShown _mapCtrl}) exitWith { false };
        ["down3d", _ctrl, _button, _xPos, _yPos, _shift, _ctrlKey, _alt] call FUNC(probeMouseHandler)
    }];

    _mouseArea ctrlAddEventHandler ["MouseMoving", {
        params ["_ctrl", "_xPos", "_yPos"];
        private _mapCtrl = (ctrlParent _ctrl) displayCtrl 51;
        if (!isNull _mapCtrl && {ctrlShown _mapCtrl}) exitWith { false };
        ["move3d", _ctrl, 0, _xPos, _yPos, false, false, false] call FUNC(probeMouseHandler)
    }];

    _mouseArea ctrlAddEventHandler ["MouseButtonUp", {
        params ["_ctrl", "_button", "_xPos", "_yPos", "_shift", "_ctrlKey", "_alt"];
        private _mapCtrl = (ctrlParent _ctrl) displayCtrl 51;
        if (!isNull _mapCtrl && {ctrlShown _mapCtrl}) exitWith { false };
        ["up3d", _ctrl, _button, _xPos, _yPos, _shift, _ctrlKey, _alt] call FUNC(probeMouseHandler)
    }];
};

private _map = _disp displayCtrl 51;
if (!isNull _map) then {
    _map ctrlAddEventHandler ["MouseButtonDown", {
        params ["_mapCtrl", "_button", "_xPos", "_yPos", "_shift", "_ctrl", "_alt"];
        ["down2d", _mapCtrl, _button, _xPos, _yPos, _shift, _ctrl, _alt] call FUNC(probeMouseHandler)
    }];

    _map ctrlAddEventHandler ["MouseMoving", {
        params ["_mapCtrl", "_xPos", "_yPos"];
        ["move2d", _mapCtrl, 0, _xPos, _yPos, false, false, false] call FUNC(probeMouseHandler)
    }];

    _map ctrlAddEventHandler ["MouseButtonUp", {
        params ["_mapCtrl", "_button", "_xPos", "_yPos", "_shift", "_ctrl", "_alt"];
        ["up2d", _mapCtrl, _button, _xPos, _yPos, _shift, _ctrl, _alt] call FUNC(probeMouseHandler)
    }];
};
