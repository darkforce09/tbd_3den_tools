#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_init3DEN.sqf
    Author: Darkforce
    Description:
        Initializes the AI Bridge inside Eden Editor: registers ExtensionCallback
        wakeup handling, attaches 3D/2D frame and probe rendering hooks, binds
        Alt+Click / Alt+Drag / Alt+Shift+Drag mouse probes and Ctrl+Shift+A, and
        syncs the active world metadata to the Rust spatial cache.
    Parameter(s): None
    Returns: None
*/

if (!hasInterface) exitWith {};

call EFUNC(main,registerCallbackHandler);

private _cbRegistry = uiNamespace getVariable [QEGVAR(main,callbackHandlers), createHashMap];
_cbRegistry set ["ai_bridge.wakeup", {
    call FUNC(drainPendingRpc);
}];
uiNamespace setVariable [QEGVAR(main,callbackHandlers), _cbRegistry];

call FUNC(configureBridge);

if (!is3DEN) exitWith {};

// Replace any previous mission-level EachFrame / Draw3D handlers cleanly.
private _prevFrameEh = uiNamespace getVariable [QGVAR(eachFrameEh), -1];
if (_prevFrameEh >= 0) then {
    removeMissionEventHandler ["EachFrame", _prevFrameEh];
};
private _frameEh = addMissionEventHandler ["EachFrame", {
    if (is3DEN) then {
        call FUNC(onFrame);
    };
}];
uiNamespace setVariable [QGVAR(eachFrameEh), _frameEh];

private _prevDraw3DEh = uiNamespace getVariable [QGVAR(draw3DEh), -1];
if (_prevDraw3DEh >= 0) then {
    removeMissionEventHandler ["Draw3D", _prevDraw3DEh];
};
private _draw3DEh = addMissionEventHandler ["Draw3D", {
    if (is3DEN) then {
        [controlNull, true] call FUNC(renderProbes);
    };
}];
uiNamespace setVariable [QGVAR(draw3DEh), _draw3DEh];

// Initialize world terrain metadata in Rust whenever worldName changes.
if (worldName != "" && {(uiNamespace getVariable [QGVAR(lastInitWorld), ""]) != worldName}) then {
    private _worldInit = call FUNC(collectWorldInit);
    (["terrain.init_world", _worldInit] call EFUNC(main,callExtension)) params ["_ok"];
    if (_ok) then {
        uiNamespace setVariable [QGVAR(lastInitWorld), worldName];
    };
};

[false] call FUNC(pushContext);

// Attach Display3DEN (313) keyboard, 3D viewport mouse, and 2D Map (IDC 51) handlers once per display instance.
[] spawn {
    disableSerialization;
    waitUntil { !isNull (findDisplay 313) || {!is3DEN} };
    if (!is3DEN) exitWith {};

    private _disp = findDisplay 313;
    private _boundDisp = uiNamespace getVariable [QGVAR(boundDisplay313), displayNull];
    if (_disp isEqualTo _boundDisp) exitWith {};
    uiNamespace setVariable [QGVAR(boundDisplay313), _disp];

    // Ctrl + Shift + A (DIK_A = 30) opens the Ask AI tactical dialog from anywhere in 3DEN.
    _disp displayAddEventHandler ["KeyDown", {
        params ["_display", "_key", "_shift", "_ctrl", "_alt"];
        if (_key == 30 && {_ctrl} && {_shift} && {!_alt}) exitWith {
            ["", false] call FUNC(openAskDialog);
            true
        };
        false
    }];

    // 3D viewport Alt+Click (viewshed) / Alt+Drag (3D LOS) / Alt+Shift+Drag (focus box) when 2D map is hidden.
    _disp displayAddEventHandler ["MouseButtonDown", {
        params ["_display", "_button", "_xPos", "_yPos", "_shift", "_ctrl", "_alt"];
        private _mapCtrl = _display displayCtrl 51;
        if (!isNull _mapCtrl && {ctrlShown _mapCtrl}) exitWith { false };
        ["down3d", _display, _button, _xPos, _yPos, _shift, _ctrl, _alt] call FUNC(probeMouseHandler)
    }];

    _disp displayAddEventHandler ["MouseMoving", {
        params ["_display", "_dX", "_dY"];
        private _mapCtrl = _display displayCtrl 51;
        if (!isNull _mapCtrl && {ctrlShown _mapCtrl}) exitWith { false };
        private _mPos = getMousePosition;
        ["move3d", _display, 0, _mPos param [0, 0.5], _mPos param [1, 0.5], false, false, false] call FUNC(probeMouseHandler)
    }];

    _disp displayAddEventHandler ["MouseButtonUp", {
        params ["_display", "_button", "_xPos", "_yPos", "_shift", "_ctrl", "_alt"];
        private _mapCtrl = _display displayCtrl 51;
        if (!isNull _mapCtrl && {ctrlShown _mapCtrl}) exitWith { false };
        ["up3d", _display, _button, _xPos, _yPos, _shift, _ctrl, _alt] call FUNC(probeMouseHandler)
    }];

    private _map = _disp displayCtrl 51;
    if (!isNull _map) then {
        // Map Draw keeps RPC polling at 60 FPS even when the 2D Map pauses EachFrame!
        _map ctrlAddEventHandler ["Draw", {
            params ["_mapCtrl"];
            call FUNC(onFrame);
            [_mapCtrl, false] call FUNC(renderProbes);
        }];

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
};
