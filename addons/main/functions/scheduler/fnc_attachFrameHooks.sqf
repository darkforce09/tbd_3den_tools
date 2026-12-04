#include "\z\tbd_3den_tools\addons\main\script_component.hpp"
/*
    File: fnc_attachFrameHooks.sqf
    Author: Darkforce
    Description:
        Attaches the single EachFrame (systems) and Draw3D (renderers) mission
        event handlers for 3DEN, then, once per Display3DEN instance, the 2D map
        Draw hook (systems + renderers) and publishes "main.editorDisplayReady".
        Mission event handler ids are mission-scoped, so they live in
        missionNamespace and die with the mission instead of going stale.
    Parameter(s): None
    Returns: None
*/

if (!is3DEN) exitWith {};

private _fnc_attachMissionHooks = {
    {
        removeMissionEventHandler _x;
    } forEach (missionNamespace getVariable [QGVAR(frameHooks), []]);

    missionNamespace setVariable [QGVAR(frameHooks), [
        ["EachFrame", addMissionEventHandler ["EachFrame", {
            if (is3DEN) then {
                call FUNC(runSystems);
            };
        }]],
        ["Draw3D", addMissionEventHandler ["Draw3D", {
            if (is3DEN) then {
                [controlNull, true] call FUNC(runRenderers);
            };
        }]]
    ]];
};

call _fnc_attachMissionHooks;

[_fnc_attachMissionHooks] spawn {
    params ["_reattachMissionHooks"];
    disableSerialization;
    waitUntil { !isNull (findDisplay 313) || {!is3DEN} };
    if (!is3DEN) exitWith {};

    // Re-attach after Display3DEN finishes opening; a mission reset during load drops the first set.
    call _reattachMissionHooks;

    private _display = findDisplay 313;
    if (_display isEqualTo (STATE get "boundDisplay")) exitWith {};
    STATE set ["boundDisplay", _display];

    private _mapCtrl = _display displayCtrl 51;
    if (!isNull _mapCtrl) then {
        // The open 2D map pauses EachFrame; its Draw event keeps systems ticking at frame rate.
        _mapCtrl ctrlAddEventHandler ["Draw", {
            params ["_mapCtrl"];
            call FUNC(runSystems);
            [_mapCtrl, false] call FUNC(runRenderers);
        }];
    };

    ["main.editorDisplayReady", [_display]] call FUNC(publish);
};
