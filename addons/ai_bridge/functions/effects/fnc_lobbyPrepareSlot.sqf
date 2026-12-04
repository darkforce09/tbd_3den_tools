#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_lobbyPrepareSlot.sqf
    Author: Darkforce
    Description:
        Activates the target side tab in Display #70, resolves the requested
        (squad, role) across ALL rows of IDC 109 (scroll-independent), and
        highlights + focuses that row so native Spacebar/Enter can claim it.
    Parameter(s):
        _params (HashMap): LobbySelectSlotRequest DTO
    Returns:
        HashMap: {status, message, selected_slot, was_slotted, prev_side}
*/

disableSerialization;
params [["_params", createHashMap, [createHashMap]]];

private _disp = findDisplay 70;
if (isNull _disp) exitWith {
    createHashMapFromArray [
        ["status", "not_in_lobby"],
        ["message", "MP Role Assignment lobby (Display #70) is not open"]
    ]
};

private _sideKey = [_params getOrDefault ["side", ""]] call FUNC(normalizeLobbySide);
if (_sideKey == "unassigned") exitWith {
    createHashMapFromArray [
        ["status", "not_found"],
        ["message", format ["Unknown lobby side '%1'", _params getOrDefault ["side", ""]]]
    ]
};

private _sideIdc = switch (_sideKey) do {
    case "blufor": { 104 };
    case "opfor": { 105 };
    case "indfor": { 106 };
    case "civ": { 107 };
    case "virtual": {
        private _v = _disp displayCtrl 132;
        [131, 132] select (!isNull _v && {ctrlEnabled _v})
    };
    default { -1 };
};

private _sideBtn = _disp displayCtrl _sideIdc;
if (isNull _sideBtn || {!(ctrlEnabled _sideBtn)}) exitWith {
    createHashMapFromArray [
        ["status", "not_found"],
        ["message", format ["Side '%1' is not enabled in this mission", _sideKey]]
    ]
};

ctrlActivate _sideBtn;

private _rolesCtrl = _disp displayCtrl 109;
private _count = lbSize _rolesCtrl;
private _squads = [];
private _curSquad = nil;
private _squadIdx = 0;

for "_row" from 0 to (_count - 1) do {
    private _val = _rolesCtrl lbValue _row;
    private _txt = _rolesCtrl lbText _row;
    if (_val < 0) then {
        _curSquad = [_squadIdx, _txt, _row, []];
        _squads pushBack _curSquad;
        _squadIdx = _squadIdx + 1;
    } else {
        if (isNil "_curSquad") then {
            _curSquad = [_squadIdx, "Unassigned Group", _row, []];
            _squads pushBack _curSquad;
            _squadIdx = _squadIdx + 1;
        };
        private _roles = _curSquad select 3;
        _roles pushBack [count _roles, _val, _row, _txt];
    };
};

private _reqRow = _params get "row_index";
private _reqSquadName = _params get "squad";
private _reqSquadIdx = _params get "squad_index";
private _reqRoleName = _params get "role";
private _reqRoleIdx = _params get "role_index";

private _matchedSlot = nil;
{
    _x params ["_sIdx", "_sName", "", "_sRoles"];
    private _squadOk = true;
    if (!isNil "_reqSquadIdx" && {_reqSquadIdx isEqualType 0}) then {
        _squadOk = (_sIdx == round _reqSquadIdx);
    };
    if (_squadOk && {!isNil "_reqSquadName"} && {_reqSquadName isEqualType ""} && {_reqSquadName != ""}) then {
        _squadOk = ((toLower _sName) find (toLower _reqSquadName)) >= 0;
    };

    if (_squadOk || {!isNil "_reqRow" && {_reqRow isEqualType 0}}) then {
        {
            _x params ["_rIdx", "_slotId", "_rowIdx", "_rLabel"];
            private _roleOk = true;
            if (!isNil "_reqRow" && {_reqRow isEqualType 0}) then {
                _roleOk = (_rowIdx == round _reqRow);
            } else {
                if (!isNil "_reqRoleIdx" && {_reqRoleIdx isEqualType 0}) then {
                    _roleOk = (_rIdx == round _reqRoleIdx);
                };
                if (_roleOk && {!isNil "_reqRoleName"} && {_reqRoleName isEqualType ""} && {_reqRoleName != ""}) then {
                    _roleOk = ((toLower _rLabel) find (toLower _reqRoleName)) >= 0;
                };
            };
            if (_roleOk) exitWith {
                _matchedSlot = createHashMapFromArray [
                    ["side", _sideKey],
                    ["squad", _sName],
                    ["role", _rLabel],
                    ["row_index", _rowIdx],
                    ["slot_id", _slotId]
                ];
            };
        } forEach _sRoles;
    };
    if (!isNil "_matchedSlot") exitWith {};
} forEach _squads;

if (isNil "_matchedSlot") exitWith {
    createHashMapFromArray [
        ["status", "not_found"],
        ["message", format ["No matching slot found on side '%1'", _sideKey]]
    ]
};

// Check current local player slotting state in IDC 114.
private _poolCtrl = _disp displayCtrl 114;
private _myName = ctrlText (_disp displayCtrl 701);
private _wasSlotted = false;
private _prevSide = "unassigned";
(lnbSize _poolCtrl) params ["_pRows"];
for "_i" from 0 to (_pRows - 1) do {
    private _pName = _poolCtrl lnbText [_i, 0];
    private _pOwner = _poolCtrl lnbValue [_i, 0];
    private _isMe = (_pOwner > 0 && {_pOwner == clientOwner})
        || {_pName == _myName}
        || {(_pName find (_myName + " (")) == 0};
    if (_isMe) exitWith {
        _prevSide = [_poolCtrl lnbPicture [_i, 0]] call FUNC(normalizeLobbySide);
        _wasSlotted = _prevSide != "unassigned";
    };
};

private _targetRow = _matchedSlot get "row_index";
private _prevTracked = STATE get "myLobbySlot";
if (_wasSlotted
    && {_prevSide == _sideKey}
    && {!isNil "_prevTracked"}
    && {_prevTracked isEqualType createHashMap}
    && {(_prevTracked getOrDefault ["side", ""]) == _sideKey}
    && {(_prevTracked getOrDefault ["row_index", -1]) == _targetRow}) exitWith {
    createHashMapFromArray [
        ["status", "already_slotted"],
        ["message", format ["Already slotted into '%1' -> '%2' (%3)", _matchedSlot get "squad", _matchedSlot get "role", _sideKey]],
        ["selected_slot", _matchedSlot],
        ["was_slotted", true],
        ["prev_side", _prevSide]
    ]
};

_rolesCtrl lbSetCurSel _targetRow;
ctrlSetFocus _rolesCtrl;

createHashMapFromArray [
    ["status", "prepared"],
    ["message", format ["Selected row %1 ('%2' -> '%3') on side '%4'", _targetRow, _matchedSlot get "squad", _matchedSlot get "role", _sideKey]],
    ["selected_slot", _matchedSlot],
    ["was_slotted", _wasSlotted],
    ["prev_side", _prevSide]
]
