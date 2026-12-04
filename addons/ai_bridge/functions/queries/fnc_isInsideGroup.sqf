#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_isInsideGroup.sqf
    Author: Darkforce
    Description:
        Checks whether a control sits (directly or nested) inside the
        controls group with the given IDC.
    Parameter(s):
        _ctrl (Control): Control to test
        _groupIdc (Number): IDC of the controls group
    Returns:
        Boolean: true when one of the control's parent groups has _groupIdc
*/

disableSerialization;
params [["_ctrl", controlNull, [controlNull]], ["_groupIdc", -1, [0]]];

private _inside = false;
private _parent = ctrlParentControlsGroup _ctrl;
while {!isNull _parent} do {
    if (ctrlIDC _parent == _groupIdc) exitWith {
        _inside = true;
    };
    _parent = ctrlParentControlsGroup _parent;
};

_inside
