#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_tickProbeDrag.sqf
    Author: Darkforce
    Description:
        Per-frame system: drives an active Alt+Drag sightline or Alt+Shift+Drag
        focus zone gesture from the current mouse position, so the probe follows
        the cursor even when no MouseMoving event fires.
    Parameter(s): None
    Returns: None
*/

disableSerialization;
private _disp = findDisplay 313;
if (isNull _disp) exitWith {};

private _dragSt = STATE get "probeDragState";
if (!isNil "_dragSt") then {
    private _mPos = getMousePosition;
    private _mx = _mPos param [0, 0.5];
    private _my = _mPos param [1, 0.5];
    private _mapCtrlDrag = _disp displayCtrl 51;
    if (!isNull _mapCtrlDrag && {ctrlShown _mapCtrlDrag}) then {
        ["move2d", _mapCtrlDrag, 0, _mx, _my, false, false, false] call FUNC(probeMouseHandler);
    } else {
        ["move3d", _disp, 0, _mx, _my, false, false, false] call FUNC(probeMouseHandler);
    };
};
