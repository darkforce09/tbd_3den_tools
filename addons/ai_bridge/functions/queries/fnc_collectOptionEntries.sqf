#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_collectOptionEntries.sqf
    Author: Darkforce
    Description:
        Reads the value controls of an engine options display into
        SettingEntry HashMaps keyed by control class (see fnc_optionKey).
        Labels come from the matching "Text" control. When a slider and an
        edit share a key (Visibility), the slider wins: the engine reads the
        slider and ignores the edit.
    Parameter(s):
        _display (Display): Options display
    Returns:
        Array: [entries (SettingEntry HashMaps), controlByKey (HashMap key -> Control)]
*/

disableSerialization;
params [["_display", displayNull, [displayNull]]];

private _all = allControls _display;
private _labels = createHashMap;
private _byKey = createHashMap;
{
    private _type = ctrlType _x;
    if (_type in [0, 13]) then {
        private _key = [ctrlClassName _x, true] call FUNC(optionKey);
        if (_key != "" && {ctrlText _x != ""}) then { _labels set [_key, ctrlText _x]; };
    };
    // CT_EDIT (2), CT_SLIDER (3), CT_COMBO (4), CT_LISTBOX (5), CT_TOOLBOX (6), CT_XLISTBOX (42), CT_XSLIDER (43), CT_CHECKBOX (77)
    if (_type in [2, 3, 4, 5, 6, 42, 43, 77]) then {
        private _key = [ctrlClassName _x, false] call FUNC(optionKey);
        private _prev = _byKey get _key;
        if (isNil "_prev" || {ctrlType _prev == 2}) then { _byKey set [_key, _x]; };
    };
} forEach _all;

private _entries = [];
{
    private _ctrl = _x;
    private _key = [ctrlClassName _ctrl, false] call FUNC(optionKey);
    if ((_byKey getOrDefault [_key, controlNull]) isEqualTo _ctrl) then {
        private _type = ctrlType _ctrl;
        private _entry = createHashMapFromArray [
            ["key", _key],
            ["label", _labels getOrDefault [_key, _key]],
            ["tooltip", ctrlTooltip _ctrl],
            ["editable", ctrlEnabled _ctrl]
        ];
        switch (true) do {
            case (_type == 77): { _entry set ["kind", "checkbox"]; _entry set ["value", cbChecked _ctrl]; };
            case (_type in [3, 43]): {
                (sliderRange _ctrl) params [["_min", 0], ["_max", 1]];
                _entry set ["kind", "slider"];
                _entry set ["value", sliderPosition _ctrl];
                _entry set ["min", _min];
                _entry set ["max", _max];
            };
            case (_type == 2): { _entry set ["kind", "edit"]; _entry set ["value", ctrlText _ctrl]; };
            default {
                private _options = [];
                for "_i" from 0 to (((lbSize _ctrl) min 256) - 1) do {
                    _options pushBack createHashMapFromArray [["value", _i], ["label", _ctrl lbText _i]];
                };
                _entry set ["kind", "list"];
                _entry set ["value", lbCurSel _ctrl];
                _entry set ["options", _options];
            };
        };
        _entries pushBack _entry;
    };
} forEach _all;

[_entries, _byKey]
