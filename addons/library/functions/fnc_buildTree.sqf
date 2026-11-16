#include "\z\tbd_3den_tools\addons\library\script_component.hpp"
#include "\z\tbd_3den_tools\addons\library\ui\idcs.hpp"
/*
    File: fnc_buildTree.sqf
    Author: Darkforce
    Description:
        Populates the tree control from a sorted list of "/" composition paths.
    Parameter(s):
        _paths   (Array):   Array of path strings
        _display (Display): Active TBD_Library_Dialog display
        _filter  (String):  Optional case-insensitive substring filter
    Returns: None
*/

params [
    ["_paths", [], [[]]],
    ["_display", displayNull, [displayNull]],
    ["_filter", "", [""]]
];

if (isNull _display) exitWith {};

private _ctrlTree = _display displayCtrl IDC_TBD_LIBRARY_TREE;
tvClear _ctrlTree;

private _sorted = +_paths;
_sorted sort true;

if (_filter != "") then {
    private _needle = toLower _filter;
    _sorted = _sorted select { (toLower _x) find _needle != -1 };
};

private _pathCache = createHashMap;

{
    private _fullPathStr = _x;
    private _parts = _fullPathStr splitString "/\";
    private _itemName = _parts deleteAt ((count _parts) - 1);

    private _currentTreePath = [];
    private _currentStringPath = "";

    {
        private _folderName = _x;
        if (_currentStringPath == "") then {
            _currentStringPath = _folderName;
        } else {
            _currentStringPath = _currentStringPath + "/" + _folderName;
        };

        if (_currentStringPath in _pathCache) then {
            _currentTreePath = _pathCache get _currentStringPath;
        } else {
            private _idx = _ctrlTree tvAdd [_currentTreePath, _folderName];
            private _nodePath = _currentTreePath + [_idx];
            _ctrlTree tvSetPicture [_nodePath, "\a3\3DEN\Data\Displays\Display3DEN\PanelLeft\entityList_layer_ca.paa"];
            _ctrlTree tvSetPictureColor [_nodePath, [1, 1, 1, 1]];
            _ctrlTree tvSetData [_nodePath, "FOLDER:" + _currentStringPath];
            _currentTreePath = _nodePath;
            _pathCache set [_currentStringPath, +_currentTreePath];
        };
    } forEach _parts;

    if (_itemName != "(Empty)") then {
        private _idx = _ctrlTree tvAdd [_currentTreePath, _itemName];
        private _leafPath = _currentTreePath + [_idx];
        _ctrlTree tvSetPicture [_leafPath, "\a3\3DEN\Data\Displays\Display3DEN\PanelRight\modeComposition_ca.paa"];
        _ctrlTree tvSetPictureColor [_leafPath, [1, 1, 1, 1]];
        _ctrlTree tvSetData [_leafPath, _fullPathStr];
    };
} forEach _sorted;

tvExpandAll _ctrlTree;
_ctrlTree ctrlEnable true;
