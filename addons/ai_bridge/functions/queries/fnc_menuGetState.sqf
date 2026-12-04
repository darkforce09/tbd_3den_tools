#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_menuGetState.sqf
    Author: Darkforce
    Description:
        RPC menu_get_state: classifies the top display, snapshots its
        controls, and adds the session rows and server details when the
        server browser is on top.
    Parameter(s):
        _params (HashMap): MenuGetStateRequest DTO
    Returns:
        HashMap: MenuStateResponse
*/

disableSerialization;
params [["_params", createHashMap, [createHashMap]]];

private _includeHidden = _params getOrDefault ["include_hidden", false];
(call FUNC(topDisplay)) params ["_displays", "_top"];
private _res = createHashMapFromArray [
    ["screen", "other"],
    ["active_display_idds", _displays apply {ctrlIDD _x}]
];
if (isNull _top) exitWith { _res };

private _snapshot = [_top, _includeHidden] call FUNC(reflectScreen);
_res set ["screen", [_snapshot get "display_class", ctrlIDD _top] call FUNC(screenKind)];
_res set ["display", _snapshot];
if ((_res get "screen") == "server_browser") then {
    _res set ["server_browser", [_top] call FUNC(collectServerBrowser)];
};

_res
