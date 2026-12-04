#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_settingsGet.sqf
    Author: Darkforce
    Description:
        RPC settings_get: reads the settings of a category - the open engine
        options display (video, audio, game), the key bindings, or the CBA
        settings registry - optionally filtered by a case-insensitive
        substring of key, label, or group.
    Parameter(s):
        _params (HashMap): {category, filter?}
    Returns:
        HashMap: SettingsGetResponse
*/

disableSerialization;
params [["_params", createHashMap, [createHashMap]]];

private _category = _params getOrDefault ["category", ""];
private _filter = toLower (_params getOrDefault ["filter", ""]);
private _res = createHashMapFromArray [["category", _category], ["available", true], ["entries", []]];

private _entries = switch (_category) do {
    case "cba": { call FUNC(collectCbaSettings) };
    case "controls": { call FUNC(collectKeyBindings) };
    default {
        private _class = ([_category] call FUNC(settingsCategoryInfo)) select 0;
        private _display = findDisplay getNumber (configFile >> _class >> "idd");
        if (isNull _display) then { nil } else {
            _res set ["display", [_display, false] call FUNC(reflectScreen)];
            ([_display] call FUNC(collectOptionEntries)) select 0
        }
    };
};

if (isNil "_entries") exitWith {
    _res set ["available", false];
    _res set ["message", ["The options display is not open", "CBA settings initialize with a mission or the 3DEN editor"] select (_category == "cba")];
    _res
};

if (_filter != "") then {
    _entries = _entries select {
        private _entry = _x;
        (["key", "label", "group"] findIf { (toLower (_entry getOrDefault [_x, ""]) find _filter) >= 0 }) >= 0
    };
};
_res set ["entries", _entries];
_res
