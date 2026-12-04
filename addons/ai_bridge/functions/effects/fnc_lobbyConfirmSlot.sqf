#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_lobbyConfirmSlot.sqf
    Author: Darkforce
    Description:
        Records the confirmed local lobby slot assignment in component state so
        subsequent lobby_get_state calls report assigned_to_me and known_slot.
    Parameter(s):
        _params (HashMap): {slot: LobbySlotRef}
    Returns:
        HashMap: {ok: true}
*/

params [["_params", createHashMap, [createHashMap]]];

private _slot = _params get "slot";
if (!isNil "_slot" && {_slot isEqualType createHashMap}) then {
    STATE set ["myLobbySlot", _slot];
};

createHashMapFromArray [["ok", true]]
