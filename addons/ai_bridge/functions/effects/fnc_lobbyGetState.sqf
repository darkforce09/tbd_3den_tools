#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_lobbyGetState.sqf
    Author: Darkforce
    Description:
        Deterministically reads the complete MP Role Assignment lobby (Display
        #70): all sides (BLUFOR, OPFOR, INDFOR, CIV, Virtual/Spectator), all
        squads and ordered role slots across every enabled side regardless of
        scrollbar position, and the complete ordered player list with sides and
        slotting status.
    Parameter(s):
        _params (HashMap): Unused
    Returns:
        HashMap: LobbyStateResponse structure
*/

disableSerialization;
params [["_params", createHashMap, [createHashMap]]];

private _stage = "other";
if (!isNull (findDisplay 46)) then {
    _stage = "live_mission";
} else {
    if (!isNull (findDisplay 52) || {!isNull (findDisplay 53)} || {!isNull (findDisplay 37)}) then {
        _stage = "briefing";
    } else {
        if (!isNull (findDisplay 70)) then {
            _stage = "role_assignment";
        } else {
            if (!isNull (findDisplay 132)) then {
                _stage = "host_settings";
            } else {
                if (is3DEN) then { _stage = "eden_editor"; };
            };
        };
    };
};

private _disp = findDisplay 70;
if (isNull _disp) exitWith {
    createHashMapFromArray [
        ["in_lobby", false],
        ["active_stage", _stage],
        ["mission_name", missionName],
        ["world_name", worldName],
        ["my_name", profileName],
        ["can_continue", false],
        ["current_side", ""],
        ["current_role_row", -1],
        ["sides", []],
        ["players", []]
    ]
};

private _myName = ctrlText (_disp displayCtrl 701);
private _rolesCtrl = _disp displayCtrl 109;
private _poolCtrl = _disp displayCtrl 114;
private _origRoleHeader = toLower (ctrlText (_disp displayCtrl 108));
private _origSideKey = "blufor";
if ((_origRoleHeader find "opfor") >= 0) then { _origSideKey = "opfor"; };
if ((_origRoleHeader find "independent") >= 0) then { _origSideKey = "indfor"; };
if ((_origRoleHeader find "civilian") >= 0) then { _origSideKey = "civ"; };
if ((_origRoleHeader find "virtual") >= 0 || {(_origRoleHeader find "logic") >= 0}) then { _origSideKey = "virtual"; };

private _myTrackedSlot = STATE get "myLobbySlot";
private _origIdc = 104;
private _sideDefs = [
    ["blufor", 104],
    ["opfor", 105],
    ["indfor", 106],
    ["civ", 107],
    ["virtual", 132]
];
// Fallback to CA_B_Logic (131) when CA_B_Virtual (132) is hidden/disabled.
private _virtCtrl = _disp displayCtrl 132;
private _logicCtrl = _disp displayCtrl 131;
if ((isNull _virtCtrl || {!(ctrlEnabled _virtCtrl)}) && {!isNull _logicCtrl} && {ctrlEnabled _logicCtrl}) then {
    _sideDefs set [4, ["virtual", 131]];
};

private _sidesOut = [];
{
    _x params ["_sideKey", "_idc"];
    if (_sideKey == _origSideKey) then { _origIdc = _idc; };
    private _btn = _disp displayCtrl _idc;
    private _enabled = !isNull _btn && {ctrlEnabled _btn};
    private _shown = !isNull _btn && {ctrlShown _btn};
    private _label = if (isNull _btn) then { toUpper _sideKey } else { ctrlText _btn };

    private _squads = [];
    private _roleTotal = 0;

    if (_enabled) then {
        ctrlActivate _btn;
        private _count = lbSize _rolesCtrl;
        private _curSquad = nil;
        private _squadIdx = 0;

        for "_row" from 0 to (_count - 1) do {
            private _val = _rolesCtrl lbValue _row;
            private _txt = _rolesCtrl lbText _row;
            if (_val < 0) then {
                _curSquad = createHashMapFromArray [
                    ["squad_index", _squadIdx],
                    ["name", _txt],
                    ["row_index", _row],
                    ["roles", []]
                ];
                _squads pushBack _curSquad;
                _squadIdx = _squadIdx + 1;
            } else {
                if (isNil "_curSquad") then {
                    _curSquad = createHashMapFromArray [
                        ["squad_index", _squadIdx],
                        ["name", "Unassigned Group"],
                        ["row_index", _row],
                        ["roles", []]
                    ];
                    _squads pushBack _curSquad;
                    _squadIdx = _squadIdx + 1;
                };
                private _rolesArr = _curSquad get "roles";
                private _assignedToMe = !isNil "_myTrackedSlot"
                    && {_myTrackedSlot isEqualType createHashMap}
                    && {(_myTrackedSlot getOrDefault ["side", ""]) == _sideKey}
                    && {(_myTrackedSlot getOrDefault ["row_index", -1]) == _row};
                _rolesArr pushBack (createHashMapFromArray [
                    ["role_index", count _rolesArr],
                    ["slot_id", _val],
                    ["row_index", _row],
                    ["label", _txt],
                    ["assigned_to_me", _assignedToMe]
                ]);
                _roleTotal = _roleTotal + 1;
            };
        };
    };

    _sidesOut pushBack (createHashMapFromArray [
        ["side", _sideKey],
        ["label", _label],
        ["idc", _idc],
        ["enabled", _enabled],
        ["shown", _shown],
        ["squad_count", count _squads],
        ["role_count", _roleTotal],
        ["squads", _squads]
    ]);
} forEach _sideDefs;

// Restore the originally active side tab.
private _restoreBtn = _disp displayCtrl _origIdc;
if (!isNull _restoreBtn && {ctrlEnabled _restoreBtn}) then {
    ctrlActivate _restoreBtn;
};

private _playersOut = [];
(lnbSize _poolCtrl) params ["_pRows"];
for "_i" from 0 to (_pRows - 1) do {
    private _pName = _poolCtrl lnbText [_i, 0];
    private _pPing = _poolCtrl lnbText [_i, 1];
    private _pOwner = _poolCtrl lnbValue [_i, 0];
    private _pPic = _poolCtrl lnbPicture [_i, 0];
    private _pSide = [_pPic] call FUNC(normalizeLobbySide);
    private _slotted = _pSide != "unassigned";
    private _isHost = (_pOwner == 2) || {((toLower _pName) find "(host)") >= 0};
    private _isMe = (_pOwner > 0 && {_pOwner == clientOwner})
        || {_pName == _myName}
        || {(_pName find (_myName + " (")) == 0};

    private _pEntry = createHashMapFromArray [
        ["index", _i],
        ["name", _pName],
        ["ping", _pPing],
        ["owner_id", _pOwner],
        ["side", _pSide],
        ["slotted", _slotted],
        ["is_host", _isHost],
        ["is_me", _isMe]
    ];
    if (_isMe && {_slotted} && {!isNil "_myTrackedSlot"} && {_myTrackedSlot isEqualType createHashMap}) then {
        if ((_myTrackedSlot getOrDefault ["side", ""]) == _pSide) then {
            _pEntry set ["known_slot", _myTrackedSlot];
        };
    };
    _playersOut pushBack _pEntry;
};

createHashMapFromArray [
    ["in_lobby", true],
    ["active_stage", _stage],
    ["mission_name", ctrlText (_disp displayCtrl 101)],
    ["world_name", ctrlText (_disp displayCtrl 102)],
    ["my_name", _myName],
    ["can_continue", ctrlEnabled (_disp displayCtrl 1)],
    ["current_side", _origSideKey],
    ["current_role_row", lbCurSel _rolesCtrl],
    ["sides", _sidesOut],
    ["players", _playersOut]
]
