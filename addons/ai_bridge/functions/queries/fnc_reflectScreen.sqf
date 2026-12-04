#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_reflectScreen.sqf
    Author: Darkforce
    Description:
        Builds a ScreenSnapshot of one display: IDD, config class, and every
        interactive control (buttons, edits, sliders, lists, trees, checkboxes)
        in engine order. Static text, pictures, groups, and maps are skipped.
    Parameter(s):
        _display (Display): Display to read
        _includeHidden (Boolean): Include hidden controls (default false)
    Returns:
        HashMap: ScreenSnapshot
*/

disableSerialization;
params [["_display", displayNull, [displayNull]], ["_includeHidden", false, [false]]];

private _controls = [];
{
    // CT_STATIC (0), CT_STRUCTURED_TEXT (13), CT_CONTROLS_GROUP (15), CT_MAP (100), CT_MAP_MAIN (101)
    if ((_includeHidden || {ctrlShown _x}) && {!(ctrlType _x in [0, 13, 15, 100, 101])}) then {
        _controls pushBack ([_x] call FUNC(reflectControl));
    };
} forEach (allControls _display);

createHashMapFromArray [
    ["idd", ctrlIDD _display],
    ["display_class", [_display] call FUNC(resolveDisplayClass)],
    ["controls", _controls]
]
