#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_focusCamera.sqf
    Author: Darkforce
    Description:
        Moves the 3DEN camera above a map position, pans the 2D map there, and
        refreshes the pushed editor context. Shared by the focus_camera RPC and
        the apply_ops focus_camera operation.
    Parameter(s):
        _params (HashMap): {xy: [x, y], alt_agl_m: Number}
    Returns:
        HashMap: {ok: true}
*/

params [["_params", createHashMap, [createHashMap]]];

private _xy = _params getOrDefault ["xy", [0, 0]];
private _alt = _params getOrDefault ["alt_agl_m", 180];
private _tx = _xy param [0, 0];
private _ty = _xy param [1, 0];
private _tz = getTerrainHeightASL [_tx, _ty];
move3DENCamera [[_tx, _ty, _tz + _alt], true];

disableSerialization;
private _disp = findDisplay 313;
if (!isNull _disp) then {
    private _mapCtrl = _disp displayCtrl 51;
    if (!isNull _mapCtrl) then {
        _mapCtrl ctrlMapAnimAdd [0.2, 0.16, [_tx, _ty, 0]];
        ctrlMapAnimCommit _mapCtrl;
    };
};
call FUNC(pushContext);
createHashMapFromArray [["ok", true]]
