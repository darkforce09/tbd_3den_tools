#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_editorInvokeMenu.sqf
    Author: Darkforce
    Description:
        RPC editor_invoke_menu: invokes a 3DEN menu item (by class name or
        index path) the way a click does - its action script with the menu
        control and path, or do3DENAction on its data when it has no script -
        or presses a toolbar button by IDC.
    Parameter(s):
        _params (HashMap): EditorInvokeMenuRequest DTO
    Returns:
        HashMap: EditorInvokeMenuResponse
*/

disableSerialization;
params [["_params", createHashMap, [createHashMap]]];

private _fail = {
    params ["_status", "_tbdMessage"];
    createHashMapFromArray [["ok", false], ["status", _status], ["message", _tbdMessage], ["active_display_idds", allDisplays apply {ctrlIDD _x}]]
};

private _display = findDisplay 313;
if (isNull _display) exitWith { ["not_in_editor", "The 3DEN editor is not open"] call _fail };

private _toolbarIdc = _params getOrDefault ["toolbar_idc", -1];
if (_toolbarIdc >= 0) exitWith {
    private _btn = _display displayCtrl _toolbarIdc;
    if (isNull _btn) exitWith { ["not_found", format ["No toolbar button with IDC %1", _toolbarIdc]] call _fail };
    if (!ctrlEnabled _btn) exitWith { ["disabled", format ["Toolbar button '%1' is disabled", ctrlClassName _btn]] call _fail };
    private _tbdMessage = format ["Pressed toolbar button '%1'", ctrlClassName _btn];
    ctrlActivate _btn;
    createHashMapFromArray [
        ["ok", true], ["status", "invoked"], ["message", _tbdMessage],
        ["active_display_idds", allDisplays apply {ctrlIDD _x}]
    ]
};

private _cfgControls = configFile >> "Display3DEN" >> "Controls";
private _cfgRoot = _cfgControls >> "MenuStrip" >> "Items";
private _menu = _display displayCtrl getNumber (_cfgControls >> "MenuStrip" >> "idc");

private _path = _params getOrDefault ["path", []];
private _className = _params getOrDefault ["class_name", ""];
if (_className != "") then {
    private _matches = [];
    private _walk = {
        {
            if ((_x get "class_name") == _className || {(_x get "data") == _className}) then { _matches pushBack (_x get "path"); };
            (_x getOrDefault ["children", []]) call _walk;
        } forEach _this;
    };
    ([_menu, [], getArray (_cfgRoot >> "items"), _cfgRoot] call FUNC(collectMenuItems)) call _walk;
    _path = if (count _matches == 1) then { _matches select 0 } else { _matches };
    if (count _matches > 1) then { _path = ["ambiguous", _matches]; };
};

if (_path isEqualTo [] || {(_path select 0) isEqualType ""}) exitWith {
    if (_path isEqualTo []) then {
        ["not_found", format ["No menu item '%1'", _className]] call _fail
    } else {
        ["ambiguous", format ["'%1' matches several items at paths %2; use path", _className, _path select 1]] call _fail
    }
};

private _parent = _path select [0, count _path - 1];
if ((_path select (count _path - 1)) >= (_menu menuSize _parent)) exitWith { ["not_found", format ["No menu item at path %1", _path]] call _fail };
if (!(_menu menuEnabled _path)) exitWith { ["disabled", format ["Menu item '%1' is disabled", _menu menuText _path]] call _fail };

private _action = _menu menuAction _path;
private _data = _menu menuData _path;
// Menu actions run synchronously and may overwrite non-private caller locals.
private _tbdMessage = format ["Invoked '%1' (%2)", _menu menuText _path, [_data, _action] select (_action != "")];
if (_action != "") then {
    [_menu, _path] call compile _action;
} else {
    do3DENAction _data;
};

createHashMapFromArray [
    ["ok", true], ["status", "invoked"], ["message", _tbdMessage],
    ["active_display_idds", allDisplays apply {ctrlIDD _x}]
]
