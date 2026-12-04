#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_collectCameraSnapshot.sqf
    Author: Darkforce
    Description:
        Reads the 3DEN camera position/direction, the 3D look target, and the
        2D map viewport center.
    Parameter(s): None
    Returns:
        HashMap: CameraSnapshot {pos_xy_asl, alt_atl_m, dir_vec, look_target_xy_asl, map_center_xy_asl, map_open}
*/

disableSerialization;
private _disp = findDisplay 313;
private _mapCtrl = if (!isNull _disp) then { _disp displayCtrl 51 } else { controlNull };
private _mapOpen = !isNull _mapCtrl && {ctrlShown _mapCtrl};

private _camPosAgl = positionCameraToWorld [0, 0, 0];
private _camAheadAgl = positionCameraToWorld [0, 0, 1];
private _camPosAsl = AGLToASL _camPosAgl;
private _camDir = _camPosAgl vectorFromTo _camAheadAgl;
private _lookAgl = screenToWorld [0.5, 0.5];
private _lookAsl = AGLToASL _lookAgl;

private _mapCenterAsl = _lookAsl;
if (!isNull _mapCtrl) then {
    private _mc = _mapCtrl ctrlMapScreenToWorld [0.5, 0.5];
    private _mcx = _mc param [0, _lookAsl select 0];
    private _mcy = _mc param [1, _lookAsl select 1];
    _mapCenterAsl = [_mcx, _mcy, getTerrainHeightASL [_mcx, _mcy]];
};

private _cameraSnap = createHashMapFromArray [
    ["pos_xy_asl", (_camPosAsl apply { ROUND_TO(_x,100) })],
    ["alt_atl_m", ROUND_TO(_camPosAgl select 2,100)],
    ["dir_vec", (_camDir apply { ROUND_TO(_x,1000) })],
    ["look_target_xy_asl", (_lookAsl apply { ROUND_TO(_x,100) })],
    ["map_center_xy_asl", (_mapCenterAsl apply { ROUND_TO(_x,100) })],
    ["map_open", _mapOpen]
];

_cameraSnap
