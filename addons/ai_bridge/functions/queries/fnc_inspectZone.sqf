#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_inspectZone.sqf
    Author: Darkforce
    Description:
        Performs a detailed live 3DEN inspection of a rectangular, elliptical,
        or polygonal FocusZone by composing terrain sampling, terrain features
        (buildings, trees, walls/rocks, roads), and placed mission entities.
    Parameter(s):
        _params (HashMap): {zone: FocusZone (required), grid_steps: Number}
    Returns:
        HashMap: InspectZoneResponse structure
*/

params [["_params", createHashMap, [createHashMap]]];

private _zone = _params get "zone";
private _steps = (_params getOrDefault ["grid_steps", 17]) max 5 min 41;

private _result = createHashMapFromArray [["zone", _zone]];
_result merge ([_zone, _steps] call FUNC(sampleZoneTerrain));
_result merge ([_zone] call FUNC(collectZoneFeatures));
_result merge ([_zone] call FUNC(collectZoneEntities));
_result
