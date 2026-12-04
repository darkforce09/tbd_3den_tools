#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_collectCbaSettings.sqf
    Author: Darkforce
    Description:
        Reads every CBA setting of the loaded mods from the CBA settings
        registry (cba_settings_allSettings / cba_settings_default entries
        [default, name, type, typeData, category, title, tooltip, ...]) with
        its current effective value. Returns nil before CBA settings exist
        (main menu without a mission).
    Parameter(s): None
    Returns:
        Array: SettingEntry HashMaps, or nil when CBA settings are not initialized
*/

private _names = missionNamespace getVariable ["cba_settings_allSettings", []];
private _registry = missionNamespace getVariable ["cba_settings_default", objNull];
if (_names isEqualTo [] || {isNull _registry}) exitWith { nil };

private _text = { if ((_this select [0, 4]) == "STR_" || {(_this select [0, 5]) == "$STR_"}) then { localize _this } else { _this } };
private _entries = [];
{
    private _info = _registry getVariable [_x, []];
    _info params ["", "", ["_type", ""], ["_data", []], ["_category", ""], ["_title", ""], ["_tooltip", ""]];
    private _value = [_x] call CBA_settings_fnc_get;
    if !(_value isEqualTypeAny [0, "", true, []]) then { _value = str _value; };
    if (_title isEqualType []) then { _title = _title param [0, ""]; };
    if (_category isEqualType []) then { _category = _category param [0, ""]; };
    if !(_tooltip isEqualType "") then { _tooltip = ""; };
    private _entry = createHashMapFromArray [
        ["key", _x],
        ["label", _title call _text],
        ["tooltip", _tooltip call _text],
        ["group", _category call _text],
        ["value", _value],
        ["editable", true]
    ];
    switch (toUpper _type) do {
        case "CHECKBOX": { _entry set ["kind", "checkbox"]; };
        case "LIST": {
            _data params [["_values", []], ["_labels", []]];
            _entry set ["kind", "list"];
            _entry set ["options", _values apply { createHashMapFromArray [["value", _x], ["label", (_labels param [_forEachIndex, str _x]) call _text]] }];
        };
        case "SLIDER": { _entry set ["kind", "slider"]; _entry set ["min", _data param [0, 0]]; _entry set ["max", _data param [1, 1]]; };
        case "TIME": { _entry set ["kind", "time"]; _entry set ["min", _data param [0, 0]]; _entry set ["max", _data param [1, 86400]]; };
        case "COLOR": { _entry set ["kind", "color"]; };
        default { _entry set ["kind", "edit"]; };
    };
    _entries pushBack _entry;
} forEach _names;

_entries
