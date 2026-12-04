#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_reflectControl.sqf
    Author: Darkforce
    Description:
        Reads one control into a ScreenControl HashMap: identity, text,
        enabled/shown state, and the value of checkbox, list, combo,
        xlistbox, toolbox, and slider controls. List rows are read with
        lbText only: other list accessors crash the game on engine-owned
        lists such as the server browser session list.
    Parameter(s):
        _ctrl (Control): Control to read
    Returns:
        HashMap: ScreenControl
*/

disableSerialization;
params [["_ctrl", controlNull, [controlNull]]];

private _type = ctrlType _ctrl;
private _entry = createHashMapFromArray [
    ["idc", ctrlIDC _ctrl],
    ["class_name", ctrlClassName _ctrl],
    ["ctrl_type", _type],
    ["text", ctrlText _ctrl],
    ["tooltip", ctrlTooltip _ctrl],
    ["enabled", ctrlEnabled _ctrl],
    ["shown", ctrlShown _ctrl]
];

// CT_CHECKBOX (77); CT_COMBO (4), CT_LISTBOX (5), CT_TOOLBOX (6), CT_XLISTBOX (42); CT_SLIDER (3), CT_XSLIDER (43)
switch (true) do {
    case (_type == 77): {
        _entry set ["checked", cbChecked _ctrl];
    };
    case (_type in [4, 5, 6, 42]): {
        _entry set ["selected_index", lbCurSel _ctrl];
        private _options = [];
        for "_i" from 0 to (((lbSize _ctrl) min 256) - 1) do {
            _options pushBack (_ctrl lbText _i);
        };
        _entry set ["options", _options];
    };
    case (_type in [3, 43]): {
        (sliderRange _ctrl) params [["_min", 0], ["_max", 1]];
        _entry set ["slider", createHashMapFromArray [
            ["value", sliderPosition _ctrl],
            ["min", _min],
            ["max", _max]
        ]];
    };
};

_entry
