#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_sampleZoneTerrain.sqf
    Author: Darkforce
    Description:
        Samples a steps x steps elevation grid over a zone's bounding box and,
        for samples inside the zone, elevation range, slope statistics, and the
        surface type breakdown.
    Parameter(s):
        _zone  (HashMap): FocusZone structure
        _steps (Number):  Grid samples per axis (5..41)
    Returns:
        HashMap: {min_elev_asl_m, max_elev_asl_m, relief_m, mean_slope_deg, max_slope_deg,
                  surface_breakdown_pct, elevation_grid_rows}
*/

params [
    ["_zone", createHashMap, [createHashMap]],
    ["_steps", 17, [0]]
];

private _cAsl = _zone getOrDefault ["center_xy_asl", [0, 0, 0]];
private _cx = _cAsl select 0;
private _cy = _cAsl select 1;
private _hw = ((_zone getOrDefault ["width_m", 400]) * 0.5) max 5.0;
private _hh = ((_zone getOrDefault ["height_m", 400]) * 0.5) max 5.0;

private _samples = [];
for "_iy" from 0 to (_steps - 1) do {
    private _sy = (_cy - _hh) + (_iy / (_steps - 1)) * (2.0 * _hh);
    for "_ix" from 0 to (_steps - 1) do {
        _samples pushBack [(_cx - _hw) + (_ix / (_steps - 1)) * (2.0 * _hw), _sy];
    };
};
private _inZone = [_zone, _samples] call FUNC(zoneContainsPoints);

private _minZ = 1e9;
private _maxZ = -1e9;
private _sumSlope = 0;
private _maxSlope = 0;
private _sampleCnt = 0;
private _surfCounts = createHashMap;
private _elevRows = [];
private _row = [];

{
    _x params ["_sx", "_sy"];
    private _z = getTerrainHeightASL [_sx, _sy];
    _row pushBack ROUND_TO(_z,100);

    if (_inZone select _forEachIndex) then {
        if (_z < _minZ) then { _minZ = _z; };
        if (_z > _maxZ) then { _maxZ = _z; };
        private _nrm = surfaceNormal [_sx, _sy];
        private _slp = acos ((_nrm param [2, 1]) max -1 min 1);
        _sumSlope = _sumSlope + _slp;
        if (_slp > _maxSlope) then { _maxSlope = _slp; };
        _sampleCnt = _sampleCnt + 1;

        private _sType = if (surfaceIsWater [_sx, _sy]) then { "water" } else { surfaceType [_sx, _sy] };
        _surfCounts set [_sType, (_surfCounts getOrDefault [_sType, 0]) + 1];
    };

    if (count _row == _steps) then {
        _elevRows pushBack _row;
        _row = [];
    };
} forEach _samples;
if (_sampleCnt == 0) then {
    _minZ = getTerrainHeightASL [_cx, _cy];
    _maxZ = _minZ;
    _sampleCnt = 1;
};

private _surfPct = createHashMap;
{
    _surfPct set [_x, ROUND_TO((_y / _sampleCnt) * 100,10)];
} forEach _surfCounts;

createHashMapFromArray [
    ["min_elev_asl_m", ROUND_TO(_minZ,100)],
    ["max_elev_asl_m", ROUND_TO(_maxZ,100)],
    ["relief_m", ROUND_TO(_maxZ - _minZ,100)],
    ["mean_slope_deg", ROUND_TO(_sumSlope / _sampleCnt,10)],
    ["max_slope_deg", ROUND_TO(_maxSlope,10)],
    ["surface_breakdown_pct", _surfPct],
    ["elevation_grid_rows", _elevRows]
]
