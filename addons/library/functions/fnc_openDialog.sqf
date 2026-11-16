#include "\z\tbd_3den_tools\addons\library\script_component.hpp"
#include "\z\tbd_3den_tools\addons\library\ui\idcs.hpp"
/*
    File: fnc_openDialog.sqf
    Author: Darkforce
    Description:
        Opens the Global Composition Library dialog, binds keyboard/focus
        handlers, and populates the composition tree.
    Parameter(s): None
    Returns: None
*/

disableSerialization;
private _display = findDisplay 313 createDisplay "TBD_Library_Dialog";
if (isNull _display) exitWith {};

private _ctrlTree = _display displayCtrl IDC_TBD_LIBRARY_TREE;
_ctrlTree ctrlAddEventHandler ["KeyDown", { _this call FUNC(onTreeKeyDown) }];

private _ctrlSearch = _display displayCtrl IDC_TBD_LIBRARY_SEARCH;
_ctrlSearch ctrlAddEventHandler ["SetFocus", {
    params ["_ctrl"];
    if (ctrlText _ctrl == localize LSTRING(Search_Placeholder)) then {
        _ctrl ctrlSetText "";
        _ctrl ctrlSetTextColor [1, 1, 1, 1];
    };
}];
_ctrlSearch ctrlAddEventHandler ["KillFocus", {
    params ["_ctrl"];
    if (ctrlText _ctrl == "") then {
        _ctrl ctrlSetText (localize LSTRING(Search_Placeholder));
        _ctrl ctrlSetTextColor [0.7, 0.7, 0.7, 1];
    };
}];

private _ctrlDetailsName = _display displayCtrl IDC_TBD_LIBRARY_DETAILS_NAME;
_ctrlDetailsName ctrlAddEventHandler ["KeyDown", {
    params ["_ctrl", "_key"];
    if (_key in [28, 156]) exitWith {
        [ctrlParent _ctrl] call FUNC(commitDetailRename);
        true
    };
    false
}];

private _ctrlInputName = _display displayCtrl IDC_TBD_LIBRARY_INPUT_NAME;
_ctrlInputName ctrlAddEventHandler ["KeyDown", {
    params ["_ctrl", "_key"];
    if (_key in [28, 156]) exitWith {
        [ctrlParent _ctrl] call FUNC(saveComposition);
        true
    };
    false
}];

[_display] call FUNC(refreshTree);
