#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_sampleSightline.sqf
    Author: Darkforce
    Description:
        Evaluates one observer (1.8m AGL) -> target (1.5m AGL) sightline against
        live terrain, foliage, and objects and classifies the first blocker.
    Parameter(s):
        _startXY (Array): Observer [x, y]
        _endXY   (Array): Target [x, y]
    Returns:
        HashMap: Sightline probe snapshot {from_xy_asl, to_xy_asl, clear, visibility, distance_3d_m, blocker_type, hit_pos_asl, ...}
*/

params ["_startXY", "_endXY"];
private _x1 = _startXY select 0;
private _y1 = _startXY select 1;
private _x2 = _endXY select 0;
private _y2 = _endXY select 1;
private _obsH = 1.8;
private _tgtH = 1.5;
private _p1 = [_x1, _y1, (getTerrainHeightASL [_x1, _y1]) + _obsH];
private _p2 = [_x2, _y2, (getTerrainHeightASL [_x2, _y2]) + _tgtH];

private _hits = lineIntersectsSurfaces [_p1, _p2, objNull, objNull, true, 1, "VIEW", "FIRE"];
private _clear = (count _hits) == 0;
private _hitPos = _p2;
private _bType = "none";

if (!_clear) then {
    (_hits select 0) params ["_iPos", "", "_iObj", "_iParent"];
    _hitPos = _iPos;
    private _objRef = [_iParent, _iObj] select (!isNull _iObj);
    if (isNull _objRef) then {
        _bType = "terrain";
    } else {
        private _cls = typeOf _objRef;
        if (_cls != "") then {
            _bType = _cls;
        } else {
            private _mName = (getModelInfo _objRef) param [0, "static_object"];
            _bType = ["static_object", _mName] select (_mName != "");
        };
    };
};

private _vis = [objNull, "VIEW"] checkVisibility [_p1, _p2];
private _d3 = _p1 vectorDistance _p2;

createHashMapFromArray [
    ["from_xy_asl", (_p1 apply { ROUND_TO(_x,100) })],
    ["to_xy_asl", (_p2 apply { ROUND_TO(_x,100) })],
    ["observer_h_agl", _obsH],
    ["target_h_agl", _tgtH],
    ["clear", _clear],
    ["visibility", ROUND_TO(_vis,1000)],
    ["distance_3d_m", ROUND_TO(_d3,10)],
    ["blocker_type", _bType],
    ["hit_pos_asl", (_hitPos apply { ROUND_TO(_x,100) })]
]
