#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_opSpawnLibraryComposition.sqf
    Author: Darkforce
    Description:
        apply_ops operation spawn_library_composition: reads a composition from the global library
        and restores it into 3DEN, optionally re-anchored at a new XY.
        Runs inside the caller's collect3DENHistory transaction.
    Parameter(s):
        _opMap (HashMap): Operation fields
        _res   (HashMap): Result record {op, ok}; filled in place (ok, id, count, error)
    Returns: None
*/

params [
    ["_opMap", createHashMap, [createHashMap]],
    ["_res", createHashMap, [createHashMap]]
];

private _libPath = _opMap getOrDefault ["path", ""];
private _anchorXY = _opMap get "anchor_xy";
private _layerName = _opMap getOrDefault ["layer_name", ""];
if (_layerName == "") then {
    private _parts = _libPath splitString "/";
    _layerName = _parts param [(count _parts) - 1, "TBD_AI_Composition"];
};

(["read", _libPath] call EFUNC(library,database)) params ["_dbOk", "_rawData", "_dbErr"];
if (!_dbOk || {_rawData == ""} || {_rawData == "FOLDER"}) then {
    _res set ["error", ["Empty or folder composition", _dbErr] select (_dbErr != "")];
} else {
    private _soData = parseSimpleArray _rawData;
    if (isNil "_soData" || {!(_soData isEqualType [])} || {_soData isEqualTo []}) then {
        _res set ["error", "Invalid serialized composition array"];
    } else {
        // Translate composition XY centroid to anchor_xy while preserving terrain-relative AGL heights.
        if (!isNil "_anchorXY" && {_anchorXY isEqualType []} && {count _anchorXY >= 2}) then {
            private _ax = _anchorXY select 0;
            private _ay = _anchorXY select 1;
            private _sumX = 0;
            private _sumY = 0;
            private _cnt = 0;
            {
                private _p = _x param [2, [0, 0, 0]];
                if (_p isEqualType "") then { _p = parseSimpleArray _p; };
                if (_p isEqualType [] && {count _p >= 2}) then {
                    _sumX = _sumX + (_p select 0);
                    _sumY = _sumY + (_p select 1);
                    _cnt = _cnt + 1;
                };
            } forEach _soData;

            if (_cnt > 0) then {
                private _cx0 = _sumX / _cnt;
                private _cy0 = _sumY / _cnt;
                private _dx = _ax - _cx0;
                private _dy = _ay - _cy0;

                {
                    private _p = _x param [2, [0, 0, 0]];
                    if (_p isEqualType "") then { _p = parseSimpleArray _p; };
                    if (_p isEqualType [] && {count _p >= 3}) then {
                        private _oldX = _p select 0;
                        private _oldY = _p select 1;
                        private _oldZ = _p select 2;
                        private _modeStr = _x param [11, "Object"];
                        private _nx = _oldX + _dx;
                        private _ny = _oldY + _dy;
                        if (_modeStr in ["Marker", "Waypoint"]) then {
                            _x set [2, [_nx, _ny, _oldZ]];
                        } else {
                            // PosWorld Z is ASL; preserve height offset relative to local terrain!
                            private _aglOffset = _oldZ - (getTerrainHeightASL [_oldX, _oldY]);
                            private _nz = (getTerrainHeightASL [_nx, _ny]) + _aglOffset;
                            _x set [2, [_nx, _ny, _nz]];
                        };
                    };
                } forEach _soData;
            };
        };

        [_soData, _layerName] call EFUNC(cso,restoreObjects);
        _res set ["ok", true];
        _res set ["count", count _soData];
    };
};
