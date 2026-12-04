#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_setEntityTransform.sqf
    Author: Darkforce
    Description:
        Places a 3DEN object entity through its 3DEN "position" (ATL) and
        "rotation" attributes, which 3DEN keeps, undoes, and saves - unlike
        setDir/setVectorDirAndUp, which 3DEN overwrites. With snapping, the
        height is measured from the highest terrain or object surface below
        the point (the entity itself ignored).
    Parameter(s):
        _ent (Object): 3DEN object entity
        _xy (Array): World [x, y]
        _zOffset (Number): Height above ground, or above the snapped surface
        _rotation (Array): [pitch, bank, yaw] in degrees, or [] to keep the current rotation
        _snap (Boolean): Snap to the surface below
    Returns: None
*/

params [
    ["_ent", objNull, [objNull]],
    ["_xy", [0, 0], [[]]],
    ["_zOffset", 0, [0]],
    ["_rotation", [], [[]]],
    ["_snap", false, [false]]
];

_xy params [["_px", 0], ["_py", 0]];
private _z = _zOffset;
if (_snap) then {
    private _terrainZ = getTerrainHeightASL [_px, _py];
    private _hits = lineIntersectsSurfaces [[_px, _py, _terrainZ + 1000], [_px, _py, _terrainZ - 1], _ent, objNull, true, 1, "GEOM", "NONE"];
    private _surfaceZ = if (_hits isEqualTo []) then { _terrainZ } else { ((_hits select 0) select 0) select 2 };
    _z = (_surfaceZ - _terrainZ) + _zOffset;
};

if (_rotation isNotEqualTo []) then {
    _ent set3DENAttribute ["rotation", [_rotation] call FUNC(pybToEdenRotation)];
};
_ent set3DENAttribute ["position", [_px, _py, _z]];
