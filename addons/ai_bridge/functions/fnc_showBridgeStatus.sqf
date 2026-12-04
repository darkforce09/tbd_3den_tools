#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_showBridgeStatus.sqf
    Author: Darkforce
    Description:
        Queries ai_bridge.status from the Rust extension and displays a status
        notification inside 3DEN and systemChat.
    Parameter(s): None
    Returns: None
*/

if (is3DEN && {(uiNamespace getVariable [QGVAR(lastInitWorld), ""]) != worldName}) then {
    call FUNC(init3DEN);
};

(["ai_bridge.status", createHashMap] call EFUNC(main,callExtension)) params ["_ok", "_res"];
if (!_ok || {!(_res isEqualType createHashMap)}) exitWith {};

private _port = _res getOrDefault ["port", 19833];
private _running = _res getOrDefault ["server_running", false];
private _wName = _res getOrDefault ["world_name", worldName];
if (_wName == "") then {
    _wName = worldName;
};
private _tiles = _res getOrDefault ["terrain_tiles_cached", 0];

private _msg = format [localize LSTRING(Msg_StatusFmt), _port, _running, _wName, _tiles];
systemChat _msg;
if (is3DEN) then {
    [_msg, 0] call BIS_fnc_3DENNotification;
};
