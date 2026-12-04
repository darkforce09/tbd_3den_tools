#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_init3DEN.sqf
    Author: Darkforce
    Description:
        Initializes the AI Bridge inside Eden Editor: mirrors precompiled CBA
        functions into missionNamespace after empty-scenario resets, registers
        ExtensionCallback wakeup handling, attaches 3D/2D frame and probe
        rendering hooks, binds Alt+Click / Alt+Drag / Alt+Shift+Drag mouse
        probes on MouseArea (IDC 52) & 2D Map (IDC 51), binds Ctrl+Shift+A,
        and syncs the active world metadata to the Rust spatial cache.
    Parameter(s): None
    Returns: None
*/

// Ensure precompiled functions from uiNamespace exist in missionNamespace even on 0-unit empty scenarios.
if (isNil { missionNamespace getVariable QFUNC(onFrame) }) then {
    {
        if ((_x select [0, 15]) == "tbd_3den_tools_") then {
            private _val = uiNamespace getVariable _x;
            if (!isNil "_val" && {_val isEqualType {}}) then {
                missionNamespace setVariable [_x, _val];
            };
        };
    } forEach (allVariables uiNamespace);
};

call EFUNC(main,registerCallbackHandler);

private _cbRegistry = uiNamespace getVariable [QEGVAR(main,callbackHandlers), createHashMap];
_cbRegistry set ["ai_bridge.wakeup", {
    call FUNC(drainPendingRpc);
}];
uiNamespace setVariable [QEGVAR(main,callbackHandlers), _cbRegistry];

call FUNC(configureBridge);

if (!is3DEN) exitWith {};

private _fnc_attachMissionEhs = {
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
};

call _fnc_attachMissionEhs;

// Initialize world terrain metadata in Rust whenever worldName changes.
if (worldName != "" && {(uiNamespace getVariable [QGVAR(lastInitWorld), ""]) != worldName}) then {
    private _worldInit = call FUNC(collectWorldInit);
    (["terrain.init_world", _worldInit] call EFUNC(main,callExtension)) params ["_ok"];
    if (_ok) then {
        uiNamespace setVariable [QGVAR(lastInitWorld), worldName];
    };
};

[false] call FUNC(pushContext);

// Attach Display3DEN (313) keyboard, 3D MouseArea (IDC 52), and 2D Map (IDC 51) handlers once per display instance.
[_fnc_attachMissionEhs] spawn {
    params ["_reattachEhs"];
    disableSerialization;
    waitUntil { !isNull (findDisplay 313) || {!is3DEN} };
    if (!is3DEN) exitWith {};

    // Re-ensure EachFrame & Draw3D remain attached after Display3DEN finishes opening.
    call _reattachEhs;

    private _disp = findDisplay 313;
    private _boundDisp = uiNamespace getVariable [QGVAR(boundDisplay313), displayNull];
    if (_disp isEqualTo _boundDisp) exitWith {};
    uiNamespace setVariable [QGVAR(boundDisplay313), _disp];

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
