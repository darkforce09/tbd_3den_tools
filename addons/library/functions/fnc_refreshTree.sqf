#include "\z\tbd_3den_tools\addons\library\script_component.hpp"
#include "\z\tbd_3den_tools\addons\library\ui\idcs.hpp"
/*
    File: fnc_refreshTree.sqf
    Author: Darkforce
    Description:
        Queries stored paths from SQLite and rebuilds the library tree control.
    Parameter(s):
        _display (Display): Active TBD_Library_Dialog display
        _filter  (String):  Optional case-insensitive substring filter
    Returns: None
*/

params [
    ["_display", displayNull, [displayNull]],
    ["_filter", "", [""]]
];

if (isNull _display) exitWith {};

private _ctrlTree = _display displayCtrl IDC_TBD_LIBRARY_TREE;
_ctrlTree ctrlEnable false;

(["list"] call FUNC(database)) params ["_ok", "_paths"];
if (!_ok) then { _paths = []; };

[_paths, _display, _filter] call FUNC(buildTree);
