#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_editorListMenu.sqf
    Author: Darkforce
    Description:
        RPC editor_list_menu: reads the live Display3DEN menu strip (vanilla
        and modded menus) and the toolbar buttons, locating both through the
        merged Display3DEN config.
    Parameter(s):
        _params (HashMap): EditorListMenuRequest DTO (unused)
    Returns:
        HashMap: EditorMenuResponse
*/

disableSerialization;
params [["_params", createHashMap, [createHashMap]]];

private _display = findDisplay 313;
if (isNull _display) exitWith {
    createHashMapFromArray [["available", false], ["menu", []], ["toolbar", []]]
};

private _cfgControls = configFile >> "Display3DEN" >> "Controls";
private _cfgRoot = _cfgControls >> "MenuStrip" >> "Items";
private _menu = _display displayCtrl getNumber (_cfgControls >> "MenuStrip" >> "idc");
private _items = [_menu, [], getArray (_cfgRoot >> "items"), _cfgRoot] call FUNC(collectMenuItems);

private _toolbarIdc = getNumber (_cfgControls >> "Toolbar" >> "idc");
private _toolbar = [];
{
    if (ctrlType _x in [1, 16] && {[_x, _toolbarIdc] call FUNC(isInsideGroup)}) then {
        _toolbar pushBack createHashMapFromArray [
            ["idc", ctrlIDC _x],
            ["class_name", ctrlClassName _x],
            ["tooltip", ctrlTooltip _x],
            ["enabled", ctrlEnabled _x],
            ["shown", ctrlShown _x]
        ];
    };
} forEach (allControls _display);

createHashMapFromArray [["available", true], ["menu", _items], ["toolbar", _toolbar]]
