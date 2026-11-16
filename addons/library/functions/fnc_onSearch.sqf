#include "\z\tbd_3den_tools\addons\library\script_component.hpp"
/*
    File: fnc_onSearch.sqf
    Author: Darkforce
    Description:
        Filters the composition tree as the user types in the search bar.
    Parameter(s):
        _ctrlEdit (Control): Search edit control
    Returns: None
*/

params ["_ctrlEdit"];

private _display = ctrlParent _ctrlEdit;
private _text = ctrlText _ctrlEdit;
if (_text == localize LSTRING(Search_Placeholder)) then {
    _text = "";
};

[_display, _text] call FUNC(refreshTree);
