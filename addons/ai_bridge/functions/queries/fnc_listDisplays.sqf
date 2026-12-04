#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_listDisplays.sqf
    Author: Darkforce
    Description:
        Enumerates all currently open Arma 3 displays (Main Menu, 3DEN, Host
        Settings, MP Lobby, Briefing, Live Mission, error popups) with IDD,
        control count, and a best-effort title hint.
    Parameter(s):
        _params (HashMap): Unused
    Returns:
        HashMap: {displays: Array<DisplaySummary>}
*/

disableSerialization;
params [["_params", createHashMap, [createHashMap]]];

private _displays = [];
{
    private _disp = _x;
    if (!isNull _disp) then {
        private _ctrls = allControls _disp;
        private _titleHint = "";
        {
            if (ctrlShown _x) then {
                private _txt = ctrlText _x;
                if (_txt != "" && {count _txt <= 120}) exitWith {
                    _titleHint = _txt;
                };
            };
        } forEach _ctrls;

        _displays pushBack (createHashMapFromArray [
            ["idd", ctrlIDD _disp],
            ["display_str", str _disp],
            ["control_count", count _ctrls],
            ["title_hint", _titleHint]
        ]);
    };
} forEach allDisplays;

createHashMapFromArray [["displays", _displays]]
