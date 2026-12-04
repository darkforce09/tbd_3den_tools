#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_settingsOpen.sqf
    Author: Darkforce
    Description:
        RPC settings_open: takes one step towards the options display of a
        category - pressing its engine button, running the 3DEN Options
        action, or opening the pause menu's Options hub. The caller repeats
        until the status is "open".
    Parameter(s):
        _params (HashMap): {category}
    Returns:
        HashMap: {status ("open", "opening", "unavailable"), idd, message}
*/

disableSerialization;
params [["_params", createHashMap, [createHashMap]]];

private _category = _params getOrDefault ["category", ""];
([_category] call FUNC(findSettingsOpener)) params ["_how", "_idd", "_ctrl"];
([_category] call FUNC(settingsCategoryInfo)) params ["", "", "_edenAction"];

// Opener scripts run synchronously and may overwrite non-private caller locals.
private _tbdMessage = [format ["Step '%1' towards display #%2", _how, _idd], "open the main menu, the pause menu, or the 3DEN editor first"] select (_how == "");
private _tbdResult = createHashMapFromArray [["idd", _idd], ["message", _tbdMessage]];
private _status = switch (_how) do {
    case "open": { "open" };
    case "button";
    case "hub": { ctrlActivate _ctrl; "opening" };
    case "eden": { do3DENAction _edenAction; "opening" };
    default { "unavailable" };
};

_tbdResult set ["status", _status];
_tbdResult
