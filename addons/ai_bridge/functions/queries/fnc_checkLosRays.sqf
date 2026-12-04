#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_checkLosRays.sqf
    Author: Darkforce
    Description:
        Evaluates a batch of observer -> target sightlines against live terrain,
        foliage, and objects (lineIntersectsSurfaces + checkVisibility) and
        classifies the first blocker of each ray.
    Parameter(s):
        _params (HashMap): {rays: [[x1, y1, h1, x2, y2, h2], ...], include_trees: Boolean}
    Returns:
        HashMap: {results: [{clear, visibility, blocker_type, blocker_model, hit_pos_asl}, ...]}
*/

params [["_params", createHashMap, [createHashMap]]];

private _rays = _params getOrDefault ["rays", []];
private _incTrees = _params getOrDefault ["include_trees", true];
private _results = [];

{
    _x params [
        ["_x1", 0, [0]],
        ["_y1", 0, [0]],
        ["_h1", 1.8, [0]],
        ["_x2", 0, [0]],
        ["_y2", 0, [0]],
        ["_h2", 1.5, [0]]
    ];
    private _p1 = [_x1, _y1, (getTerrainHeightASL [_x1, _y1]) + _h1];
    private _p2 = [_x2, _y2, (getTerrainHeightASL [_x2, _y2]) + _h2];
    private _hits = lineIntersectsSurfaces [_p1, _p2, objNull, objNull, true, 5, "VIEW", "FIRE"];

    private _clear = true;
    private _bType = "none";
    private _bModel = "";
    private _hitPos = _p2;

    {
        _x params ["_iPos", "_iNorm", "_iObj", "_iParent"];
        private _objRef = [_iParent, _iObj] select (!isNull _iObj);
        private _modelInfo = if (!isNull _objRef) then { (getModelInfo _objRef) param [0, ""] } else { "" };
        private _lowModel = toLowerANSI _modelInfo;
        private _cls = if (!isNull _objRef) then { typeOf _objRef } else { "" };
        private _isFoliage = (_cls == "") && {(_lowModel find "t_") == 0 || {(_lowModel find "b_") == 0} || {_lowModel find "tree" >= 0} || {_lowModel find "bush" >= 0}};

        if (_incTrees || {!_isFoliage}) exitWith {
            _clear = false;
            _hitPos = [
                (round ((_iPos select 0) * 100)) / 100,
                (round ((_iPos select 1) * 100)) / 100,
                (round ((_iPos select 2) * 100)) / 100
            ];
            if (isNull _objRef) then {
                _bType = "terrain";
            } else {
                _bModel = [_modelInfo, _cls] select (_cls != "");
                if (_isFoliage) then {
                    _bType = "tree";
                } else {
                    if (_cls != "" && {_objRef isKindOf "House"}) then {
                        _bType = "building";
                    } else {
                        _bType = ["static_object", _cls] select (_cls != "");
                    };
                };
            };
        };
    } forEach _hits;

    private _vis = if (_clear) then {
        [objNull, "VIEW"] checkVisibility [_p1, _p2]
    } else {
        0
    };

    _results pushBack (createHashMapFromArray [
        ["clear", _clear],
        ["visibility", (round (_vis * 1000)) / 1000],
        ["blocker_type", _bType],
        ["blocker_model", _bModel],
        ["hit_pos_asl", _hitPos]
    ]);
} forEach _rays;

createHashMapFromArray [["results", _results]]
