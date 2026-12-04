#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_lobbyContinue.sqf
    Author: Darkforce
    Description:
        Deterministically advances from Host Settings (IDD 132), MP Role
        Assignment (IDD 70, verifying OK is enabled), or Briefing (IDD 52/53/37)
        by activating IDC 1. Never sends raw mouse or keyboard input.
    Parameter(s):
        _params (HashMap): Unused
    Returns:
        HashMap: {ok, from_stage, display_idd, message}
*/

disableSerialization;
params [["_params", createHashMap, [createHashMap]]];

if (!isNull (findDisplay 46)) exitWith {
    createHashMapFromArray [
        ["ok", true],
        ["from_stage", "live_mission"],
        ["display_idd", 46],
        ["message", "Already in live mission (Display #46)"]
    ]
};

private _briefingIdd = -1;
{
    if (!isNull (findDisplay _x)) exitWith { _briefingIdd = _x; };
} forEach [52, 53, 37];

if (_briefingIdd >= 0) exitWith {
    private _disp = findDisplay _briefingIdd;
    private _btn = _disp displayCtrl 1;
    if (isNull _btn || {!(ctrlEnabled _btn)}) exitWith {
        createHashMapFromArray [
            ["ok", false],
            ["from_stage", "briefing"],
            ["display_idd", _briefingIdd],
            ["message", format ["Briefing Continue button (IDC 1) is disabled on Display #%1", _briefingIdd]]
        ]
    };
    ctrlActivate _btn;
    createHashMapFromArray [
        ["ok", true],
        ["from_stage", "briefing"],
        ["display_idd", _briefingIdd],
        ["message", format ["Activated Continue (IDC 1) on Briefing Display #%1", _briefingIdd]]
    ]
};

private _lobbyDisp = findDisplay 70;
if (!isNull _lobbyDisp) exitWith {
    private _btn = _lobbyDisp displayCtrl 1;
    if (isNull _btn || {!(ctrlEnabled _btn)}) exitWith {
        createHashMapFromArray [
            ["ok", false],
            ["from_stage", "role_assignment"],
            ["display_idd", 70],
            ["message", "Cannot continue from Role Assignment: OK button (IDC 1) is disabled (player is not slotted)"]
        ]
    };
    ctrlActivate _btn;
    createHashMapFromArray [
        ["ok", true],
        ["from_stage", "role_assignment"],
        ["display_idd", 70],
        ["message", "Activated OK (IDC 1) on Role Assignment Display #70"]
    ]
};

private _hostDisp = findDisplay 132;
if (!isNull _hostDisp) exitWith {
    private _btn = _hostDisp displayCtrl 1;
    if (isNull _btn || {!(ctrlEnabled _btn)}) exitWith {
        createHashMapFromArray [
            ["ok", false],
            ["from_stage", "host_settings"],
            ["display_idd", 132],
            ["message", "Host Settings OK button (IDC 1) is disabled"]
        ]
    };
    ctrlActivate _btn;
    createHashMapFromArray [
        ["ok", true],
        ["from_stage", "host_settings"],
        ["display_idd", 132],
        ["message", "Activated OK (IDC 1) on Host Settings Display #132"]
    ]
};

createHashMapFromArray [
    ["ok", false],
    ["from_stage", "other"],
    ["display_idd", -1],
    ["message", "No Host Settings, Role Assignment, or Briefing display is currently open"]
]
