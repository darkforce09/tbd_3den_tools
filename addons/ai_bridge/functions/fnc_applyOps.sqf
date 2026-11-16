#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_applyOps.sqf
    Author: Darkforce
    Description:
        Executes atomic, CSO-aware 3DEN scene mutations (create_entity,
        spawn_library_composition, move_entity, add_waypoint, delete_entities,
        focus_camera) inside a single Ctrl+Z collect3DENHistory transaction.
    Parameter(s):
        _params (HashMap): ApplyOpsRequest {operations: [...], history_title: String}
    Returns:
        HashMap: ApplyOpsResponse {results: [AppliedOpResult, ...]}
*/

params [["_params", createHashMap, [createHashMap]]];

private _ops = _params getOrDefault ["operations", []];
private _results = [];

private _fnc_getOrCreateLayer = {
    params ["_lName"];
    if (_lName == "") exitWith { -1 };
    private _found = -1;
    {
        if (((_x get3DENAttribute "name") param [0, ""]) == _lName) exitWith {
            _found = _x;
        };
    } forEach (all3DENEntities param [6, []]);
    if (_found < 0) then {
        _found = -1 add3DENLayer _lName;
    };
    _found
};

collect3DENHistory {
    {
        private _opMap = _x;
        private _opTag = _opMap getOrDefault ["op", ""];
        private _res = createHashMapFromArray [
            ["op", _opTag],
            ["ok", false]
        ];

        switch (_opTag) do {
            case "create_entity": {
                private _mode = _opMap getOrDefault ["mode", "Object"];
                private _cls = _opMap getOrDefault ["class_name", ""];
                private _xy = _opMap getOrDefault ["xy", [0, 0]];
                private _zAgl = _opMap getOrDefault ["z_agl_m", 0];
                private _dir = _opMap getOrDefault ["dir_deg", 0];
                private _isEmpty = _opMap getOrDefault ["is_empty", true];
                private _alignSurf = _opMap getOrDefault ["align_to_surface", false];
                private _varName = _opMap getOrDefault ["name", ""];
                private _layerName = _opMap getOrDefault ["layer_name", ""];
                private _csoFlags = _opMap get "cso";

                private _px = _xy param [0, 0];
                private _py = _xy param [1, 0];
                private _pos3 = [_px, _py, _zAgl];

                private _ent = if (_mode == "Object") then {
                    create3DENEntity ["Object", _cls, _pos3, _isEmpty]
                } else {
                    create3DENEntity [_mode, _cls, _pos3]
                };

                private _createdOk = if (_mode == "Marker") then {
                    (_ent isEqualType "") && {_ent != ""}
                } else {
                    (_ent isEqualType objNull) && {!isNull _ent}
                };

                if (_createdOk) then {
                    if (_mode == "Marker") then {
                        _ent set3DENAttribute ["rotation", _dir];
                        if (_varName != "") then {
                            _ent set3DENAttribute ["text", _varName];
                        };
                    } else {
                        _ent setDir _dir;
                        if (_alignSurf) then {
                            private _up = surfaceNormal [_px, _py];
                            private _fwd = [sin _dir, cos _dir, 0];
                            private _right = _fwd vectorCrossProduct _up;
                            private _realFwd = _up vectorCrossProduct _right;
                            _ent setVectorDirAndUp [_realFwd, _up];
                        };
                        _ent set3DENAttribute ["position", getPosATL _ent];
                        if (_varName != "") then {
                            _ent set3DENAttribute ["Name", _varName];
                        };
                        if (_mode == "Object" && {!isNil "_csoFlags"} && {_csoFlags isEqualType createHashMap}) then {
                            _ent set3DENAttribute ["CSObject", _csoFlags getOrDefault ["simple_object", false]];
                            _ent set3DENAttribute ["CSO_Align", _csoFlags getOrDefault ["align_to_terrain", false]];
                            _ent set3DENAttribute ["CSO_Super", _csoFlags getOrDefault ["super_simple", false]];
                            _ent set3DENAttribute ["CSO_Local", _csoFlags getOrDefault ["create_locally", true]];
                        };
                    };

                    if (_layerName != "") then {
                        private _lid = [_layerName] call _fnc_getOrCreateLayer;
                        if (_lid >= 0) then {
                            _ent set3DENLayer _lid;
                        };
                    };

                    _res set ["ok", true];
                    _res set ["id", get3DENEntityID _ent];
                } else {
                    _res set ["error", format ["create3DENEntity failed for %1 '%2'", _mode, _cls]];
                };
            };

            case "spawn_library_composition": {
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
            };

            case "move_entity": {
                private _id = round (_opMap getOrDefault ["id", -1]);
                private _xy = _opMap getOrDefault ["xy", [0, 0]];
                private _zAgl = _opMap getOrDefault ["z_agl_m", 0];
                private _dirOpt = _opMap get "dir_deg";

                private _ent = get3DENEntity _id;
                private _px = _xy param [0, 0];
                private _py = _xy param [1, 0];

                if (_ent isEqualType objNull && {!isNull _ent}) then {
                    _ent setPosATL [_px, _py, _zAgl];
                    _ent set3DENAttribute ["position", [_px, _py, _zAgl]];
                    if (!isNil "_dirOpt") then {
                        _ent setDir _dirOpt;
                        _ent set3DENAttribute ["rotation", [0, 0, _dirOpt]];
                    };
                    _res set ["ok", true];
                    _res set ["id", _id];
                } else {
                    if (_ent isEqualType "" && {_ent != ""}) then {
                        _ent set3DENAttribute ["position", [_px, _py, 0]];
                        if (!isNil "_dirOpt") then {
                            _ent set3DENAttribute ["rotation", _dirOpt];
                        };
                        _res set ["ok", true];
                        _res set ["id", _id];
                    } else {
                        _res set ["error", format ["Entity ID %1 not found", _id]];
                    };
                };
            };

            case "add_waypoint": {
                private _gid = round (_opMap getOrDefault ["group_id", -1]);
                private _xy = _opMap getOrDefault ["xy", [0, 0]];
                private _wpType = _opMap getOrDefault ["waypoint_type", "Move"];

                private _grp = get3DENEntity _gid;
                if (_grp isEqualType grpNull && {!isNull _grp}) then {
                    private _wp = _grp create3DENEntity ["Waypoint", _wpType, [_xy param [0, 0], _xy param [1, 0], 0]];
                    _res set ["ok", true];
                    _res set ["id", get3DENEntityID _wp];
                } else {
                    _res set ["error", format ["Group ID %1 not found", _gid]];
                };
            };

            case "delete_entities": {
                private _ids = _opMap getOrDefault ["ids", []];
                private _toDel = [];
                {
                    private _ent = get3DENEntity (round _x);
                    if ((_ent isNotEqualTo -1) && {_ent isNotEqualTo objNull} && {_ent isNotEqualTo grpNull} && {_ent isNotEqualTo ""}) then {
                        _toDel pushBack _ent;
                    };
                } forEach _ids;
                if (_toDel isNotEqualTo []) then {
                    delete3DENEntities _toDel;
                };
                _res set ["ok", true];
                _res set ["count", count _toDel];
            };

            case "focus_camera": {
                private _xy = _opMap getOrDefault ["xy", [0, 0]];
                private _alt = _opMap getOrDefault ["alt_agl_m", 180];
                private _tx = _xy param [0, 0];
                private _ty = _xy param [1, 0];
                move3DENCamera [[_tx, _ty, (getTerrainHeightASL [_tx, _ty]) + _alt], true];
                _res set ["ok", true];
            };

            default {
                _res set ["error", format ["Unsupported mutation op '%1'", _opTag]];
            };
        };

        _results pushBack _res;
    } forEach _ops;
};

[false] call FUNC(pushContext);

createHashMapFromArray [["results", _results]]
