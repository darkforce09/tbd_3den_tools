#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_scanTerrainTiles.sqf
    Author: Darkforce
    Description:
        Scans one or more 512m x 512m spatial tiles directly from the live Arma 3
        engine (elevations, surface friction indices, road/bridge segments, static
        3D terrain objects with cached boundingBoxReal radii and buildingPos counts,
        plus placed 3DEN mission fortifications).
    Parameter(s):
        _params (HashMap): {tiles: [[tx, ty], ...], tile_size_m: Number, step_m: Number}
    Returns:
        HashMap: {tiles: [TerrainTileData, ...]}
*/

params [["_params", createHashMap, [createHashMap]]];

private _tileCoords = _params getOrDefault ["tiles", []];
private _tileSize = _params getOrDefault ["tile_size_m", 512.0];
private _stepM = _params getOrDefault ["step_m", 8.0];
if (_stepM < 2.0) then { _stepM = 2.0; };

private _samplesPerAxis = (round (_tileSize / _stepM)) + 1;
private _surfLookup = uiNamespace getVariable [QGVAR(surfaceLookup), createHashMap];
private _surfList = uiNamespace getVariable [QGVAR(surfaceList), []];
private _bboxCache = uiNamespace getVariable [QGVAR(modelBboxCache), createHashMap];
private _halfDiag = _tileSize * 0.72;

// Pre-filter placed 3DEN mission static objects/fortifications once per batch.
private _missionStatics = [];
if (is3DEN) then {
    {
        if (!isNull _x && {!(_x isKindOf "CAManBase")} && {!(_x isKindOf "Logic")}) then {
            _missionStatics pushBack _x;
        };
    } forEach ((all3DENEntities param [0, []]) select [0, 1500]);
};

private _outTiles = [];

{
    _x params [["_tx", 0, [0]], ["_ty", 0, [0]]];
    private _ox = _tx * _tileSize;
    private _oy = _ty * _tileSize;
    private _cx = _ox + (_tileSize * 0.5);
    private _cy = _oy + (_tileSize * 0.5);

    private _elevCm = [];
    private _surfIdx = [];

    for "_iy" from 0 to (_samplesPerAxis - 1) do {
        private _wy = _oy + (_iy * _stepM);
        for "_ix" from 0 to (_samplesPerAxis - 1) do {
            private _wx = _ox + (_ix * _stepM);
            _elevCm pushBack (round ((getTerrainHeightASL [_wx, _wy]) * 100));

            if (surfaceIsWater [_wx, _wy]) then {
                _surfIdx pushBack 255;
            } else {
                private _sRaw = toLowerANSI (surfaceType [_wx, _wy]);
                private _matchedIdx = _surfLookup get _sRaw;
                if (isNil "_matchedIdx") then {
                    _matchedIdx = 0;
                    private _token = (_sRaw splitString "#") param [0, ""];
                    {
                        private _candName = toLowerANSI (_x getOrDefault ["name", ""]);
                        if (_candName != "" && {(_token find _candName) >= 0 || {(_candName find _token) >= 0}}) exitWith {
                            _matchedIdx = _forEachIndex;
                        };
                    } forEach _surfList;
                    _surfLookup set [_sRaw, _matchedIdx];
                };
                _surfIdx pushBack _matchedIdx;
            };
        };
    };

    // Road & bridge segments overlapping the tile.
    private _roads = [];
    {
        (getRoadInfo _x) params [
            ["_mapType", "", [""]],
            ["_rWidth", 6, [0]],
            ["_isPed", false, [false]],
            "",
            "",
            "",
            ["_begPos", [0, 0, 0], [[]]],
            ["_endPos", [0, 0, 0], [[]]],
            ["_isBridge", false, [false]]
        ];
        if (!_isPed || {_isBridge}) then {
            private _mx = 0.5 * ((_begPos select 0) + (_endPos select 0));
            private _my = 0.5 * ((_begPos select 1) + (_endPos select 1));
            if (_mx >= (_ox - 32) && {_mx <= (_ox + _tileSize + 32)} && {_my >= (_oy - 32)} && {_my <= (_oy + _tileSize + 32)}) then {
                _roads pushBack (createHashMapFromArray [
                    ["road_type", [_mapType, "TRACK"] select (_mapType == "")],
                    ["width_m", (round (_rWidth * 10)) / 10],
                    ["is_bridge", _isBridge],
                    ["beg_xy_asl", [
                        (round ((_begPos select 0) * 10)) / 10,
                        (round ((_begPos select 1) * 10)) / 10,
                        (round ((_begPos select 2) * 10)) / 10
                    ]],
                    ["end_xy_asl", [
                        (round ((_endPos select 0) * 10)) / 10,
                        (round ((_endPos select 1) * 10)) / 10,
                        (round ((_endPos select 2) * 10)) / 10
                    ]]
                ]);
            };
        };
    } forEach ([_cx, _cy, 0] nearRoads _halfDiag);

    // Static 3D terrain objects inside the tile (buildings/walls/rocks first, then trees/bushes).
    private _obstacles = [];
    private _hardObjs = nearestTerrainObjects [[_cx, _cy, 0], ["HOUSE", "BUILDING", "WALL", "FENCE", "ROCK", "ROCKS"], _halfDiag, false, true];
    private _vegObjs = nearestTerrainObjects [[_cx, _cy, 0], ["TREE", "SMALL TREE", "BUSH"], _halfDiag, false, true];
    private _allStatic = _hardObjs + (_vegObjs select [0, (900 - (count _hardObjs)) max 150]);

    {
        private _pAsl = getPosASL _x;
        private _px = _pAsl select 0;
        private _py = _pAsl select 1;
        if (_px >= _ox && {_px <= (_ox + _tileSize)} && {_py >= _oy} && {_py <= (_oy + _tileSize)}) then {
            private _mInfo = getModelInfo _x;
            private _mName = _mInfo param [0, ""];
            private _cls = typeOf _x;
            private _cacheKey = [_cls, _mName] select (_mName != "");

            private _dims = _bboxCache get _cacheKey;
            if (isNil "_dims") then {
                private _bb = 0 boundingBoxReal _x;
                _bb params ["_bMin", "_bMax"];
                private _dx = abs ((_bMax select 0) - (_bMin select 0));
                private _dy = abs ((_bMax select 1) - (_bMin select 1));
                private _dz = abs ((_bMax select 2) - (_bMin select 2));
                private _bPosCnt = if (_cls != "" && {_x isKindOf "House"}) then { count (_x buildingPos -1) } else { 0 };
                _dims = [_dx, _dy, _dz, _bPosCnt];
                if (_cacheKey != "") then {
                    _bboxCache set [_cacheKey, _dims];
                };
            };

            _dims params ["_dx", "_dy", "_dz", "_bPosCnt"];
            private _rad = ((_dx max _dy) * 0.5) max 0.35;
            private _lowM = toLowerANSI _mName;
            private _cat = "other";
            private _physRad = _rad;

            if (_cls != "" && {_x isKindOf "House" || {_bPosCnt > 0}}) then {
                _cat = "building";
            } else {
                if ((_lowM find "wall") >= 0 || {(_lowM find "hbarrier") >= 0} || {(_lowM find "cnc") >= 0}) then {
                    _cat = "wall";
                } else {
                    if ((_lowM find "fence") >= 0 || {(_lowM find "net_") >= 0} || {(_lowM find "wire") >= 0}) then {
                        _cat = "crushable";
                    } else {
                        if ((_lowM find "rock") >= 0 || {(_lowM find "stone") >= 0} || {(_lowM find "cliff") >= 0}) then {
                            _cat = "rock";
                        } else {
                            if ((_lowM find "t_") == 0 || {(_lowM find "tree") >= 0} || {_dz > 3.2 && {_cls == ""}}) then {
                                _cat = "tree";
                                _physRad = (_rad * 0.22) max 0.32 min 1.1;
                            } else {
                                if ((_lowM find "b_") == 0 || {(_lowM find "bush") >= 0} || {(_lowM find "shrub") >= 0}) then {
                                    _cat = "bush";
                                    _physRad = 0.25;
                                } else {
                                    if (_dz >= 1.8 && {_rad >= 1.5}) then {
                                        _cat = "building";
                                    };
                                };
                            };
                        };
                    };
                };
            };

            _obstacles pushBack (createHashMapFromArray [
                ["id", _forEachIndex + 1],
                ["category", _cat],
                ["name", [_mName, _cls] select (_cls != "")],
                ["pos_xy_asl", [
                    (round (_px * 100)) / 100,
                    (round (_py * 100)) / 100,
                    (round ((_pAsl select 2) * 100)) / 100
                ]],
                ["radius_m", (round (_rad * 100)) / 100],
                ["phys_radius_m", (round (_physRad * 100)) / 100],
                ["height_m", (round ((_dz max 0.5) * 100)) / 100],
                ["yaw_deg", (round ((getDir _x) * 10)) / 10],
                ["enterable_positions", _bPosCnt]
            ]);
        };
    } forEach _allStatic;

    // Include placed 3DEN mission fortifications/structures inside this tile.
    {
        private _mp = getPosASL _x;
        private _mx = _mp select 0;
        private _my = _mp select 1;
        if (_mx >= _ox && {_mx <= (_ox + _tileSize)} && {_my >= _oy} && {_my <= (_oy + _tileSize)}) then {
            private _bb = 0 boundingBoxReal _x;
            _bb params ["_bMin", "_bMax"];
            private _dx = abs ((_bMax select 0) - (_bMin select 0));
            private _dy = abs ((_bMax select 1) - (_bMin select 1));
            private _dz = abs ((_bMax select 2) - (_bMin select 2));
            private _rad = ((_dx max _dy) * 0.5) max 0.5;
            _obstacles pushBack (createHashMapFromArray [
                ["id", (get3DENEntityID _x) max 0],
                ["category", "mission_object"],
                ["name", typeOf _x],
                ["pos_xy_asl", [
                    (round (_mx * 100)) / 100,
                    (round (_my * 100)) / 100,
                    (round ((_mp select 2) * 100)) / 100
                ]],
                ["radius_m", (round (_rad * 100)) / 100],
                ["phys_radius_m", (round (_rad * 100)) / 100],
                ["height_m", (round ((_dz max 1.0) * 100)) / 100],
                ["yaw_deg", (round ((getDir _x) * 10)) / 10],
                ["enterable_positions", count (_x buildingPos -1)]
            ]);
        };
    } forEach _missionStatics;

    _outTiles pushBack (createHashMapFromArray [
        ["tile_x", _tx],
        ["tile_y", _ty],
        ["origin_xy", [_ox, _oy]],
        ["step_m", _stepM],
        ["samples_per_axis", _samplesPerAxis],
        ["elev_cm", _elevCm],
        ["surf_idx", _surfIdx],
        ["roads", _roads],
        ["obstacles", _obstacles]
    ]);
} forEach _tileCoords;

uiNamespace setVariable [QGVAR(surfaceLookup), _surfLookup];
uiNamespace setVariable [QGVAR(modelBboxCache), _bboxCache];

createHashMapFromArray [["tiles", _outTiles]]
