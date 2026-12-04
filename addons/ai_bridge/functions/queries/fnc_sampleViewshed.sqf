#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_sampleViewshed.sqf
    Author: Darkforce
    Description:
        360-degree observer viewshed (1.8m AGL observer, 1.5m AGL targets):
        36 radial rays x 5 rings (160..800m) = 180 live intersection checks,
        aggregated per 45-degree sector, plus render spokes for the probe.
    Parameter(s):
        _originXY (Array): Observer [x, y]
    Returns:
        Array: [_snapshot (HashMap), _renderRays (Array of [obs, hit, end, clear])]
*/

params [["_originXY", [0, 0], [[]]]];

private _ox = _originXY select 0;
private _oy = _originXY select 1;
private _obsH = 1.8;
private _maxR = 800.0;
private _oz = (getTerrainHeightASL [_ox, _oy]) + _obsH;
private _pObs = [_ox, _oy, _oz];

private _sectorNames = ["N", "NE", "E", "SE", "S", "SW", "W", "NW"];
private _secVis = [0, 0, 0, 0, 0, 0, 0, 0];
private _secTot = [0, 0, 0, 0, 0, 0, 0, 0];
private _totChecks = 0;
private _visChecks = 0;
private _renderRays = [];

for "_azIdx" from 0 to 35 do {
    private _ang = _azIdx * 10;
    private _ux = sin _ang;
    private _uy = cos _ang;
    private _sIdx = (floor (((_ang + 22.5) mod 360) / 45)) min 7;

    private _firstBlockedPos = [];
    private _lastEndPos = [_ox + _ux * _maxR, _oy + _uy * _maxR, (getTerrainHeightASL [_ox + _ux * _maxR, _oy + _uy * _maxR]) + 1.5];

    {
        private _rDist = _x;
        private _tx = _ox + _ux * _rDist;
        private _ty = _oy + _uy * _rDist;
        private _pTgt = [_tx, _ty, (getTerrainHeightASL [_tx, _ty]) + 1.5];
        private _hits = lineIntersectsSurfaces [_pObs, _pTgt, objNull, objNull, true, 1, "VIEW", "FIRE"];
        private _clr = (count _hits) == 0;

        _totChecks = _totChecks + 1;
        _secTot set [_sIdx, (_secTot select _sIdx) + 1];
        if (_clr) then {
            _visChecks = _visChecks + 1;
            _secVis set [_sIdx, (_secVis select _sIdx) + 1];
        } else {
            if (count _firstBlockedPos == 0) then {
                _firstBlockedPos = (_hits select 0) select 0;
            };
        };
    } forEach [160, 320, 480, 640, 800];

    if (count _firstBlockedPos == 0) then {
        _renderRays pushBack [_pObs, _lastEndPos, _lastEndPos, true];
    } else {
        _renderRays pushBack [_pObs, _firstBlockedPos, _lastEndPos, false];
    };
};

private _sectorsMap = createHashMap;
{
    private _sv = _secVis select _forEachIndex;
    private _stCnt = (_secTot select _forEachIndex) max 1;
    _sectorsMap set [_x, ROUND_TO(_sv / _stCnt,1000)];
} forEach _sectorNames;

private _visFrac = ROUND_TO(_visChecks / (_totChecks max 1),1000);
private _vsSnap = createHashMapFromArray [
    ["observer_xy_asl", [
        ROUND_TO(_ox,100),
        ROUND_TO(_oy,100),
        ROUND_TO(_oz,100)
    ]],
    ["observer_h_agl", _obsH],
    ["max_range_m", _maxR],
    ["visible_fraction", _visFrac],
    ["sectors", _sectorsMap]
];

[_vsSnap, _renderRays]
