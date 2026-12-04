#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_settingsApply.sqf
    Author: Darkforce
    Description:
        RPC settings_apply: writes one validated setting. CBA settings go
        through CBA_settings_fnc_set (stored for the given source). Engine
        options are written into the open options display: lists and
        checkboxes directly, sliders by position plus focus - the engine only
        takes a programmatic slider position after one real key press on the
        focused slider, which the caller sends (needs_commit).
    Parameter(s):
        _params (HashMap): {category, key, value, cba_source}
    Returns:
        HashMap: {ok, needs_commit, message}
*/

disableSerialization;
params [["_params", createHashMap, [createHashMap]]];

private _category = _params getOrDefault ["category", ""];
private _key = _params getOrDefault ["key", ""];
private _value = _params getOrDefault ["value", 0];

if (_category == "cba") exitWith {
    private _ok = [_key, _value, 0, _params getOrDefault ["cba_source", "client"], true] call CBA_settings_fnc_set;
    createHashMapFromArray [["ok", _ok], ["needs_commit", false], ["message", format ["CBA_settings_fnc_set returned %1", _ok]]]
};

private _class = ([_category] call FUNC(settingsCategoryInfo)) select 0;
private _display = findDisplay getNumber (configFile >> _class >> "idd");
if (isNull _display) exitWith {
    createHashMapFromArray [["ok", false], ["needs_commit", false], ["message", format ["%1 is not open", _class]]]
};
private _ctrl = (([_display] call FUNC(collectOptionEntries)) select 1) getOrDefault [_key, controlNull];
if (isNull _ctrl) exitWith {
    createHashMapFromArray [["ok", false], ["needs_commit", false], ["message", format ["No control for '%1'", _key]]]
};

private _type = ctrlType _ctrl;
private _needsCommit = false;
switch (true) do {
    case (_type == 77): { _ctrl cbSetChecked (_value isEqualTo true); };
    case (_type in [3, 43]): {
        _ctrl sliderSetPosition _value;
        ctrlSetFocus _ctrl;
        _needsCommit = true;
    };
    case (_type == 2): { _ctrl ctrlSetText (if (_value isEqualType "") then { _value } else { str _value }); };
    default { _ctrl lbSetCurSel round _value; };
};

createHashMapFromArray [["ok", true], ["needs_commit", _needsCommit], ["message", format ["Wrote '%1'", _key]]]
