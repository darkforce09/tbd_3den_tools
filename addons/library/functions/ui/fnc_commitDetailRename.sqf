#include "\z\tbd_3den_tools\addons\library\script_component.hpp"
#include "\z\tbd_3den_tools\addons\library\ui\idcs.hpp"
/*
    File: fnc_commitDetailRename.sqf
    Author: Darkforce
    Description:
        Commits an inline rename entered in the details panel Name input box.
    Parameter(s):
        _display (Display): Active TBD_Library_Dialog display
    Returns: None
*/

params [["_display", displayNull, [displayNull]]];
if (isNull _display) exitWith {};

private _newName = ctrlText (_display displayCtrl IDC_TBD_LIBRARY_DETAILS_NAME);
[_display, _newName] call FUNC(renameSelection);
ctrlSetFocus (_display displayCtrl IDC_TBD_LIBRARY_TREE);
