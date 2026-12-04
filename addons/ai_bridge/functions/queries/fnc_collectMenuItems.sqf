#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_collectMenuItems.sqf
    Author: Darkforce
    Description:
        Recursively reads one level of a live menu strip into EditorMenuItem
        HashMaps (separators skipped). Each live entry is matched to the
        config class at the same position of the merged items[] list; the
        match is accepted only when that class's text equals the live label,
        otherwise (script-added entries) the item data stands in as class.
    Parameter(s):
        _menu (Control): Menu strip control
        _path (Array): Index path of the level to read ([] for the top level)
        _cfgItems (Array): Config item class names of this level
        _cfgRoot (Config): MenuStrip >> Items config class
    Returns:
        Array: EditorMenuItem HashMaps
*/

disableSerialization;
params [
    ["_menu", controlNull, [controlNull]],
    ["_path", [], [[]]],
    ["_cfgItems", [], [[]]],
    ["_cfgRoot", configNull, [configNull]]
];

private _items = [];
for "_i" from 0 to ((_menu menuSize _path) - 1) do {
    private _itemPath = _path + [_i];
    private _text = _menu menuText _itemPath;
    private _data = _menu menuData _itemPath;
    if (_text != "" || {_data != ""}) then {
        private _class = _cfgItems param [_i, ""];
        if (_class == "" || {getText (_cfgRoot >> _class >> "text") != _text}) then {
            _class = _data;
        };
        private _item = createHashMapFromArray [
            ["path", _itemPath],
            ["class_name", _class],
            ["text", _text],
            ["data", _data],
            ["action", _menu menuAction _itemPath],
            ["enabled", _menu menuEnabled _itemPath],
            ["checked", _menu menuChecked _itemPath]
        ];
        if ((_menu menuSize _itemPath) > 0) then {
            _item set ["children", [_menu, _itemPath, getArray (_cfgRoot >> _class >> "items"), _cfgRoot] call FUNC(collectMenuItems)];
        };
        _items pushBack _item;
    };
};

_items
