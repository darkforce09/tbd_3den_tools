#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_rpcSetFocusZone.sqf
    Author: Darkforce
    Description:
        set_focus_zone RPC: stores a FocusZone built by the Rust side (or clears
        it), optionally notifies, and refreshes the pushed editor context.
    Parameter(s):
        _params (HashMap): {zone: FocusZone, clear: Boolean, notify: Boolean}
    Returns:
        HashMap: {ok: true}
*/

params [["_params", createHashMap, [createHashMap]]];

private _doClear = _params getOrDefault ["clear", false];
if (_doClear) then {
    STATE deleteAt "focusZone";
} else {
    private _zone = _params get "zone";
    if (!isNil "_zone" && {_zone isEqualType createHashMap}) then {
        STATE set ["focusZone", _zone];
        if (_params getOrDefault ["notify", false]) then {
            private _c = _zone getOrDefault ["center_xy_asl", [0, 0, 0]];
            private _w = round (_zone getOrDefault ["width_m", 400]);
            private _h = round (_zone getOrDefault ["height_m", 400]);
            [format [localize LSTRING(Msg_FocusSet), round (_c select 0), round (_c select 1), _w, _h], 0] call BIS_fnc_3DENNotification;
        };
    };
};
call FUNC(pushContext);
createHashMapFromArray [["ok", true]]
