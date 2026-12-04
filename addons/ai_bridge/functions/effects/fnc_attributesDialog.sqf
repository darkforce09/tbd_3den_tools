#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_attributesDialog.sqf
    Author: Darkforce
    Description:
        RPC attributes_dialog: drives the live 3DEN attributes dialog
        (Display3DENEditAttributes, IDD 315) for scripted mod attributes that
        only save through their own controls. open opens it for a mission
        section or for entities; set writes the value control of an attribute
        row (by property) or of a control (by IDC/class); confirm presses OK
        so every attribute's attributeSave runs; cancel presses Cancel. The
        caller waits for the dialog to close after confirm/cancel.
    Parameter(s):
        _params (HashMap): AttributesDialogRequest DTO
    Returns:
        HashMap: AttributesDialogResponse
*/

disableSerialization;
params [["_params", createHashMap, [createHashMap]]];

private _action = _params getOrDefault ["action", "inspect"];
private _tbdReply = {
    params ["_ok", "_text"];
    private _res = createHashMapFromArray [["ok", _ok], ["message", _text]];
    private _open = findDisplay 315;
    if (!isNull _open) then {
        _res set ["dialog", [_open, false] call FUNC(reflectScreen)];
        (STATE get "attributesDialogScope") params [["_rowScope", ""], ["_rowPrefix", ""]];
        _res set ["rows", ([_open, _rowScope, _rowPrefix] call FUNC(mapAttributeRows)) apply { _x select 0 }];
    };
    _res
};

if (_action == "open") exitWith {
    // Dialog onLoad scripts run synchronously and may overwrite non-private caller locals
    // (SQF dynamic scope), so everything needed afterwards is stored before opening.
    private _scope = _params getOrDefault ["scope", ""];
    private _tbdMessage = format ["Attributes dialog for '%1'", _scope];
    if (isClass (configFile >> "Cfg3DEN" >> "Mission" >> _scope)) then {
        STATE set ["attributesDialogScope", [_scope, ""]];
        edit3DENMissionAttributes _scope;
    } else {
        private _ents = [_scope, _params getOrDefault ["entity_ids", []]] call FUNC(resolveAttributeTargets);
        if (_ents isEqualTo []) exitWith { _tbdMessage = format ["No %1 selected or found", _scope]; };
        private _first = _ents select 0;
        private _prefix = ["", typeOf _first] select (_first isEqualType objNull && {isClass (configOf _first >> "Attributes")});
        STATE set ["attributesDialogScope", [_scope, _prefix]];
        set3DENSelected _ents;
        do3DENAction "OpenAttributes";
    };
    [!isNull (findDisplay 315), _tbdMessage] call _tbdReply
};

private _dialog = findDisplay 315;
if (isNull _dialog) exitWith { [false, "The attributes dialog is not open"] call _tbdReply };

switch (_action) do {
    case "confirm": {
        ctrlActivate (_dialog displayCtrl 1);
        createHashMapFromArray [["ok", true], ["message", "Pressed OK"]]
    };
    case "cancel": {
        ctrlActivate (_dialog displayCtrl 2);
        createHashMapFromArray [["ok", true], ["message", "Pressed Cancel"]]
    };
    case "set": {
        private _property = _params getOrDefault ["property", ""];
        private _ctrl = controlNull;
        if (_property != "") then {
            (STATE get "attributesDialogScope") params [["_scope", ""], ["_prefix", ""]];
            private _pair = ([_dialog, _scope, _prefix] call FUNC(mapAttributeRows)) select {(_x select 0) == _property};
            if (_pair isNotEqualTo []) then {
                private _row = (_pair select 0) select 1;
                private _inputs = (allControls _dialog) select {
                    ctrlParentControlsGroup _x isEqualTo _row && {ctrlType _x in [2, 3, 4, 5, 6, 42, 43, 77]}
                };
                _ctrl = _inputs param [0, controlNull];
            };
        } else {
            _ctrl = [_dialog, _params getOrDefault ["idc", -1], _params getOrDefault ["class_name", ""]] call FUNC(findControl);
        };
        if (isNull _ctrl) exitWith { [false, format ["No editable control for '%1'", _property]] call _tbdReply };

        private _value = _params getOrDefault ["value", ""];
        private _type = ctrlType _ctrl;
        switch (true) do {
            case (_type == 77): { _ctrl cbSetChecked (_value isEqualTo true || {_value isEqualTo 1}); };
            case (_type in [4, 5, 6, 42]): { _ctrl lbSetCurSel round _value; };
            case (_type in [3, 43]): { _ctrl sliderSetPosition _value; };
            default { _ctrl ctrlSetText ([str _value, _value] select (_value isEqualType "")); };
        };
        [true, format ["Set '%1' (control type %2)", [ctrlClassName _ctrl, _property] select (_property != ""), _type]] call _tbdReply
    };
    default {
        [true, "Attributes dialog open"] call _tbdReply
    };
}
