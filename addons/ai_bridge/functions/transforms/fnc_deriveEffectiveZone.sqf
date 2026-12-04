#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_deriveEffectiveZone.sqf
    Author: Darkforce
    Description:
        Derives the implicit zone used when no explicit Focus Zone is set: the
        first selected trigger, else the first selected area marker, else the
        padded bounding box of two or more selected objects. A selection_bbox
        zone's center Z is 0; the caller fills in the terrain height.
    Parameter(s):
        _entities (HashMap): "entities" part of fnc_collectSelection
    Returns:
        HashMap: FocusZone structure, or an empty HashMap when nothing applies
*/

params [["_entities", createHashMap, [createHashMap]]];

private _selTrgs = _entities getOrDefault ["triggers", []];
if (_selTrgs isNotEqualTo []) exitWith {
    private _t0 = _selTrgs select 0;
    createHashMapFromArray [
        ["label", _t0 getOrDefault ["name", "Selected Trigger"]],
        ["source", "selected_trigger"],
        ["shape", ["ellipse", "rectangle"] select (_t0 getOrDefault ["is_rectangle", true])],
        ["center_xy_asl", _t0 get "center_xy_asl"],
        ["width_m", (_t0 getOrDefault ["half_width_m", 50]) * 2],
        ["height_m", (_t0 getOrDefault ["half_height_m", 50]) * 2],
        ["angle_deg", _t0 getOrDefault ["angle_deg", 0]]
    ]
};

private _areaMrks = (_entities getOrDefault ["markers", []]) select { (_x getOrDefault ["shape", ""]) in ["RECTANGLE", "ELLIPSE"] };
if (_areaMrks isNotEqualTo []) exitWith {
    private _m0 = _areaMrks select 0;
    private _ab = _m0 getOrDefault ["size_ab", [100, 100]];
    createHashMapFromArray [
        ["label", _m0 getOrDefault ["marker_name", "Selected Marker"]],
        ["source", "selected_marker"],
        ["shape", toLowerANSI (_m0 getOrDefault ["shape", "rectangle"])],
        ["center_xy_asl", _m0 get "pos_xy_asl"],
        ["width_m", (_ab select 0) * 2],
        ["height_m", (_ab select 1) * 2],
        ["angle_deg", _m0 getOrDefault ["angle_deg", 0]]
    ]
};

private _selObjs = _entities getOrDefault ["objects", []];
if (count _selObjs < 2) exitWith { createHashMap };

([_selObjs apply { _x get "pos_xy_asl" }] call FUNC(pointsBounds)) params ["_minX", "_minY", "_maxX", "_maxY"];
createHashMapFromArray [
    ["label", "Selection BBox"],
    ["source", "selection_bbox"],
    ["shape", "rectangle"],
    ["center_xy_asl", [0.5 * (_minX + _maxX), 0.5 * (_minY + _maxY), 0]],
    ["width_m", ((_maxX - _minX) + 60) max 100],
    ["height_m", ((_maxY - _minY) + 60) max 100],
    ["angle_deg", 0]
]
