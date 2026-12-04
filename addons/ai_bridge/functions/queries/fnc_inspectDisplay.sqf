#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_inspectDisplay.sqf
    Author: Darkforce
    Description:
        Inspects controls inside an open Arma 3 display by numeric IDD,
        returning IDC, class name, control type, text, tooltip, shown/enabled
        flags, screen position, and listbox/treeview state.
    Parameter(s):
        _params (HashMap): {idd: Number, only_shown: Boolean, include_list_items: Boolean}
    Returns:
        HashMap: InspectDisplayResponse structure
*/

disableSerialization;
params [["_params", createHashMap, [createHashMap]]];

private _idd = round (_params getOrDefault ["idd", -1]);
private _onlyShown = _params getOrDefault ["only_shown", true];
private _includeItems = _params getOrDefault ["include_list_items", false];

private _disp = findDisplay _idd;
if (isNull _disp) exitWith {
    createHashMapFromArray [
        ["idd", _idd],
        ["found", false],
        ["controls", []]
    ]
};

private _controls = [];
{
    private _ctrl = _x;
    private _shown = ctrlShown _ctrl;
    if (!_onlyShown || {_shown}) then {
        private _ctype = ctrlType _ctrl;
        private _pos = ctrlPosition _ctrl;
        private _entry = createHashMapFromArray [
            ["idc", ctrlIDC _ctrl],
            ["class_name", ctrlClassName _ctrl],
            ["ctrl_type", _ctype],
            ["text", ctrlText _ctrl],
            ["tooltip", ctrlTooltip _ctrl],
            ["shown", _shown],
            ["enabled", ctrlEnabled _ctrl],
            ["position", _pos apply { ROUND_TO(_x,1000) }]
        ];

        // CT_COMBO (4), CT_LISTBOX (5), CT_XLISTBOX (42), CT_LISTNBOX (102)
        if (_ctype in [4, 5, 42, 102]) then {
            _entry set ["lb_cur_sel", lbCurSel _ctrl];
            if (_includeItems) then {
                private _items = [];
                private _cap = (lbSize _ctrl) min 64;
                for "_i" from 0 to (_cap - 1) do {
                    _items pushBack (_ctrl lbText _i);
                };
                _entry set ["lb_items", _items];
            };
        };

        // CT_TREE (12)
        if (_ctype == 12) then {
            _entry set ["tv_cur_sel", tvCurSel _ctrl];
        };

        _controls pushBack _entry;
    };
} forEach (allControls _disp);

createHashMapFromArray [
    ["idd", _idd],
    ["found", true],
    ["controls", _controls]
]
