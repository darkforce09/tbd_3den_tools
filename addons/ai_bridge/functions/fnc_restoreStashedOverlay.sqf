#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_restoreStashedOverlay.sqf
    Author: Darkforce
    Description:
        Restores any [TBD AI Overlay] markers, comments, and POLYLINE routes
        that were stashed by fnc_stashOverlayForPlay upon returning to Eden
        Editor from scenario preview (onMissionPreviewEnd).
    Parameter(s): None
    Returns: None
*/

if (!is3DEN) exitWith {};

private _stashed = uiNamespace getVariable QGVAR(stashedOverlaySpecs);
if (isNil "_stashed" || {!(_stashed isEqualType [])} || {count _stashed == 0}) exitWith {};

uiNamespace setVariable [QGVAR(stashedOverlaySpecs), nil];

{
    if (_x isEqualType createHashMap) then {
        [_x] call FUNC(drawOverlay);
    };
} forEach _stashed;
