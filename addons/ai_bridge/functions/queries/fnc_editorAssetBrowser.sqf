#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_editorAssetBrowser.sqf
    Author: Darkforce
    Description:
        RPC editor_asset_browser: reads the 3DEN asset browser state and the
        rows of one asset tree (the shown one by default) below a path, to a
        depth or across the whole subtree when searching. Leaf row data is
        the placeable class name.
    Parameter(s):
        _params (HashMap): EditorAssetBrowserRequest DTO
    Returns:
        HashMap: EditorAssetBrowserResponse
*/

disableSerialization;
params [["_params", createHashMap, [createHashMap]]];

private _display = findDisplay 313;
if (isNull _display) exitWith {
    createHashMapFromArray [["available", false], ["entries", []], ["trees", []]]
};

([_display] call FUNC(editorAssetMode)) params ["_mode", "_submode", "_trees", "_shown"];
private _treeClass = _params getOrDefault ["tree", _shown];
private _res = createHashMapFromArray [
    ["available", true], ["submode", _submode], ["trees", _trees], ["tree", _treeClass],
    ["entries", []], ["truncated", false]
];
if (_mode != "") then { _res set ["mode", _mode]; };

private _treeInfo = _trees select {(_x get "class_name") == _treeClass};
if (_treeInfo isEqualTo []) exitWith { _res };
private _tv = _display displayCtrl ((_treeInfo select 0) get "idc");

private _max = _params getOrDefault ["max_entries", 500];
private _search = toLower (_params getOrDefault ["search", ""]);
private _entries = [];
private _truncated = false;
private _walk = {
    params ["_parentPath", "_levelsLeft"];
    for "_i" from 0 to ((_tv tvCount _parentPath) - 1) do {
        if (count _entries >= _max) exitWith { _truncated = true; };
        private _rowPath = _parentPath + [_i];
        private _text = _tv tvText _rowPath;
        private _data = _tv tvData _rowPath;
        private _children = _tv tvCount _rowPath;
        if (_search == "" || {(toLower _text find _search) >= 0} || {(toLower _data find _search) >= 0}) then {
            _entries pushBack createHashMapFromArray [["path", _rowPath], ["text", _text], ["data", _data], ["child_count", _children]];
        };
        if (_children > 0 && {_search != "" || {_levelsLeft > 1}}) then {
            [_rowPath, _levelsLeft - 1] call _walk;
        };
    };
};
[_params getOrDefault ["path", []], _params getOrDefault ["depth", 2]] call _walk;

_res set ["entries", _entries];
_res set ["truncated", _truncated];
_res
