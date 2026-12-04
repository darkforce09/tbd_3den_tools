#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_editorAssetMode.sqf
    Author: Darkforce
    Description:
        Reads the active 3DEN edit mode and submode from the 3DEN action
        states, and the asset trees of the right panel (located through the
        merged Display3DEN config) with the one currently shown.
    Parameter(s):
        _display (Display): Display3DEN
    Returns:
        Array: [modeKey ("" when none), submodeIndex, trees (AssetTreeInfo HashMaps), shownTreeClass]
*/

disableSerialization;
params [["_display", displayNull, [displayNull]]];

private _modes = ["Object", "Group", "Trigger", "Waypoint", "Module", "Marker"];
private _modeIdx = _modes findIf {(get3DENActionState format ["Select%1Mode", _x]) == 1};
private _submode = [1, 2, 3, 4, 5, 6] findIf {(get3DENActionState format ["SelectSubmode%1", _x]) == 1};

private _panelIdc = getNumber (configFile >> "Display3DEN" >> "Controls" >> "PanelRight" >> "idc");
private _trees = [];
private _shown = "";
{
    if (ctrlType _x == 12 && {[_x, _panelIdc] call FUNC(isInsideGroup)}) then {
        _trees pushBack createHashMapFromArray [["class_name", ctrlClassName _x], ["idc", ctrlIDC _x], ["shown", ctrlShown _x]];
        if (ctrlShown _x && {_shown == ""}) then { _shown = ctrlClassName _x; };
    };
} forEach (allControls _display);

[
    if (_modeIdx < 0) then { "" } else { toLower (_modes select _modeIdx) },
    _submode max 0,
    _trees,
    _shown
]
