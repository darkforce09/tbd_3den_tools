#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_topDisplay.sqf
    Author: Darkforce
    Description:
        Returns the open displays in stacking order and the top one. In a
        mission the map display (IDD 12) stays open while hidden, so it only
        counts while the map is visible.
    Parameter(s): None
    Returns:
        Array: [displays (Array), top display (displayNull when none)]
*/

disableSerialization;

private _displays = allDisplays select { !isNull _x && {ctrlIDD _x != 12 || {visibleMap}} };
[_displays, _displays param [count _displays - 1, displayNull]]
