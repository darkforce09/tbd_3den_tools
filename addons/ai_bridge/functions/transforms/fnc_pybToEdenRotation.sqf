#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_pybToEdenRotation.sqf
    Author: Darkforce
    Description:
        Converts a body orientation [pitch, bank, yaw] (degrees; positive pitch
        raises the nose, positive bank lowers the right side, yaw is the
        compass heading) into the 3DEN "rotation" attribute [x, y, z].
        Measured in-engine, 3DEN applies world-axis rotations in the order
        yaw about Z, then Y, then X (v' = Rx(x) Ry(y) Rz(z) v), so the body
        frame (right, forward, up) decomposes as x = atan2(up.y, up.z),
        y = asin(-up.x), z = atan2(forward.x, right.x).
    Parameter(s):
        _pyb (Array): [pitch, bank, yaw] in degrees
    Returns:
        Array: 3DEN rotation [x, y, z] in 0..360 degrees
*/

params [["_pyb", [0, 0, 0], [[]], 3]];
_pyb params [["_pitch", 0, [0]], ["_bank", 0, [0]], ["_yaw", 0, [0]]];

private _forward = [(sin _yaw) * (cos _pitch), (cos _yaw) * (cos _pitch), sin _pitch];
private _levelRight = [cos _yaw, -(sin _yaw), 0];
private _levelUp = _levelRight vectorCrossProduct _forward;
private _up = (_levelUp vectorMultiply (cos _bank)) vectorAdd (_levelRight vectorMultiply (sin _bank));
private _right = _forward vectorCrossProduct _up;

[
    (_up select 1) atan2 (_up select 2),
    asin (-((_up select 0) max -1 min 1)),
    (_forward select 0) atan2 (_right select 0)
] apply { ((_x mod 360) + 360) mod 360 }
