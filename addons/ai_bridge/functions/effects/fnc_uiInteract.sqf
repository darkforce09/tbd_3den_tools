#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_uiInteract.sqf
    Author: Darkforce
    Description:
        Executes a UI interaction on an open Arma 3 display or control
        (activate button, set text, select listbox/treeview row, toggle
        checkbox, focus control, or close display).
    Parameter(s):
        _params (HashMap): UiInteractRequest DTO
    Returns:
        HashMap: {ok: Boolean, message: String}
*/

disableSerialization;
params [["_params", createHashMap, [createHashMap]]];

private _idd = round (_params getOrDefault ["idd", -1]);
private _action = _params getOrDefault ["action", ""];

private _disp = findDisplay _idd;
if (isNull _disp) exitWith {
    createHashMapFromArray [
        ["ok", false],
        ["message", format ["Display #%1 is not open", _idd]]
    ]
};

if (_action == "close_display") exitWith {
    private _exitCode = round (_params getOrDefault ["exit_code", 2]);
    _disp closeDisplay _exitCode;
    createHashMapFromArray [
        ["ok", true],
        ["message", format ["Closed display #%1 with code %2", _idd, _exitCode]]
    ]
};

private _idcVal = _params get "idc";
if (isNil "_idcVal" || {!(_idcVal isEqualType 0)}) exitWith {
    createHashMapFromArray [
        ["ok", false],
        ["message", format ["Action '%1' requires numeric 'idc'", _action]]
    ]
};

private _idc = round _idcVal;
private _ctrl = _disp displayCtrl _idc;
if (isNull _ctrl) exitWith {
    createHashMapFromArray [
        ["ok", false],
        ["message", format ["Control IDC %1 not found on display #%2", _idc, _idd]]
    ]
};

if (_action == "compute_click_point") exitWith {
    private _pos = ctrlPosition _ctrl;
    private _cx = (_pos param [0, 0]) + ((_pos param [2, 0]) * 0.5);
    private _cy = (_pos param [1, 0]) + ((_pos param [3, 0]) * 0.5);
    private _ctype = ctrlType _ctrl;
    private _idxVal = _params get "index";
    if (!isNil "_idxVal" && {_idxVal isEqualType 0} && {_ctype in [5, 102]}) then {
        private _idx = round _idxVal;
        if (_ctype == 5) then {
            _ctrl lbSetCurSel _idx;
        } else {
            _ctrl lnbSetCurSelRow _idx;
        };
        private _rowH = 0.04;
        _cy = (_pos param [1, 0]) + ((_idx + 0.5) * _rowH);
    };
    ctrlSetFocus _ctrl;
    private _xFrac = ((_cx - safeZoneX) / (safeZoneW max 0.001)) max 0 min 1;
    private _yFrac = ((_cy - safeZoneY) / (safeZoneH max 0.001)) max 0 min 1;
    createHashMapFromArray [
        ["ok", true],
        ["x_frac", _xFrac],
        ["y_frac", _yFrac],
        ["message", format ["Computed click point (%1, %2) for control %3", _xFrac, _yFrac, _idc]]
    ]
};

private _ok = true;
private _msg = "";

switch (_action) do {
    case "activate": {
        ctrlActivate _ctrl;
        _msg = format ["Activated control %1 on display #%2", _idc, _idd];
    };
    case "set_text": {
        private _txt = _params getOrDefault ["text", ""];
        _ctrl ctrlSetText _txt;
        _msg = format ["Set text on control %1 (display #%2)", _idc, _idd];
    };
    case "lb_set_cur_sel": {
        private _idx = round (_params getOrDefault ["index", 0]);
        _ctrl lbSetCurSel _idx;
        _msg = format ["Selected listbox row %1 on control %2 (display #%3)", _idx, _idc, _idd];
    };
    case "tv_set_cur_sel": {
        private _path = _params getOrDefault ["tree_path", [0]];
        _ctrl tvSetCurSel _path;
        _msg = format ["Selected treeview path %1 on control %2 (display #%3)", _path, _idc, _idd];
    };
    case "cb_set_checked": {
        private _checked = (round (_params getOrDefault ["index", 1])) != 0;
        _ctrl cbSetChecked _checked;
        _msg = format ["Set checkbox %1 to %2 (display #%3)", _idc, _checked, _idd];
    };
    case "set_focus": {
        ctrlSetFocus _ctrl;
        _msg = format ["Focused control %1 on display #%2", _idc, _idd];
    };
    default {
        _ok = false;
        _msg = format ["Unknown ui_interact action '%1'", _action];
    };
};

createHashMapFromArray [
    ["ok", _ok],
    ["message", _msg]
]
