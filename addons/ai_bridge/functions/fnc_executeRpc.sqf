#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_executeRpc.sqf
    Author: Darkforce
    Description:
        Dispatches a main-thread SQF RPC job requested by the Rust AI Bridge
        coordinator and returns a JSON-serializable HashMap result.
    Parameter(s):
        _method (String):  Action identifier
        _params (HashMap): Action parameters
    Returns:
        HashMap: Action response data
*/

params [
    ["_method", "", [""]],
    ["_params", createHashMap, [createHashMap]]
];

switch (_method) do {
    case "collect_world_init": {
        call FUNC(collectWorldInit)
    };

    case "scan_tiles": {
        [_params] call FUNC(scanTerrainTiles)
    };

    case "check_los": {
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
    };

    case "get_context": {
        [true] call FUNC(pushContext)
    };

    case "set_focus_zone": {
        private _doClear = _params getOrDefault ["clear", false];
        if (_doClear) then {
            uiNamespace setVariable [QGVAR(focusZone), nil];
        } else {
            private _zone = _params get "zone";
            if (!isNil "_zone" && {_zone isEqualType createHashMap}) then {
                uiNamespace setVariable [QGVAR(focusZone), _zone];
                if (_params getOrDefault ["notify", false]) then {
                    private _c = _zone getOrDefault ["center_xy_asl", [0, 0, 0]];
                    private _w = round (_zone getOrDefault ["width_m", 400]);
                    private _h = round (_zone getOrDefault ["height_m", 400]);
                    ["3DENNotification", [format [localize LSTRING(Msg_FocusSet), round (_c select 0), round (_c select 1), _w, _h], 0]] call BIS_fnc_3DENNotification;
                };
            };
        };
        [false] call FUNC(pushContext);
        createHashMapFromArray [["ok", true]]
    };

    case "inspect_zone": {
        [_params] call FUNC(inspectZone)
    };

    case "draw_overlay": {
        [_params] call FUNC(drawOverlay)
    };

    case "clear_overlay": {
        private _clearProbes = _params getOrDefault ["clear_probes_and_zone", true];
        [_clearProbes] call FUNC(clearOverlay)
    };

    case "apply_ops": {
        [_params] call FUNC(applyOps)
    };

    case "vehicle_spec": {
        private _cls = _params getOrDefault ["class_name", "B_MRAP_01_F"];
        [_cls] call FUNC(inspectVehicleClass)
    };

    case "search_assets": {
        [_params] call FUNC(searchAssets)
    };

    case "swt_tables": {
        private _cached = uiNamespace getVariable QGVAR(swtTablesCache);
        if (!isNil "_cached" && {_cached isEqualType createHashMap}) exitWith { _cached };

        private _colors = ("true" configClasses (configFile >> "CfgMarkerColors")) apply { configName _x };
        private _markers = (
            "getNumber (_x >> 'scope') > 0 && {!(getText (_x >> 'markerClass') in ['NATO_Sizes', 'Locations', 'Flags'])}"
            configClasses (configFile >> "CfgMarkers")
        ) apply { configName _x };

        private _tbl = createHashMapFromArray [
            ["colors", _colors],
            ["markers", _markers]
        ];
        uiNamespace setVariable [QGVAR(swtTablesCache), _tbl];
        _tbl
    };

    case "copy_clipboard": {
        private _txt = _params getOrDefault ["text", ""];
        copyToClipboard _txt;
        createHashMapFromArray [["copied", true]]
    };

    case "focus_camera": {
        private _xy = _params getOrDefault ["xy", [0, 0]];
        private _alt = _params getOrDefault ["alt_agl_m", 180];
        private _tx = _xy param [0, 0];
        private _ty = _xy param [1, 0];
        private _tz = getTerrainHeightASL [_tx, _ty];
        move3DENCamera [[_tx, _ty, _tz + _alt], true];

        disableSerialization;
        private _disp = findDisplay 313;
        if (!isNull _disp) then {
            private _mapCtrl = _disp displayCtrl 51;
            if (!isNull _mapCtrl) then {
                _mapCtrl ctrlMapAnimAdd [0.2, 0.16, [_tx, _ty, 0]];
                ctrlMapAnimCommit _mapCtrl;
            };
        };
        [false] call FUNC(pushContext);
        createHashMapFromArray [["ok", true]]
    };

    case "entity_info": {
        private _id = round (_params getOrDefault ["id", -1]);
        private _ent = get3DENEntity _id;
        private _cls = "";
        private _posAsl = [0, 0, 0];

        if (_ent isEqualType objNull && {!isNull _ent}) then {
            _cls = typeOf _ent;
            _posAsl = getPosASL _ent;
        } else {
            if (_ent isEqualType grpNull && {!isNull _ent}) then {
                private _ldr = leader _ent;
                if (!isNull _ldr) then {
                    _cls = typeOf _ldr;
                    _posAsl = getPosASL _ldr;
                };
            } else {
                if (_ent isEqualType "" && {_ent != ""}) then {
                    _cls = markerType _ent;
                    private _mp = getMarkerPos _ent;
                    _posAsl = [_mp select 0, _mp select 1, getTerrainHeightASL [_mp select 0, _mp select 1]];
                };
            };
        };

        createHashMapFromArray [
            ["class_name", _cls],
            ["pos_xy_asl", [
                (round ((_posAsl select 0) * 100)) / 100,
                (round ((_posAsl select 1) * 100)) / 100,
                (round ((_posAsl select 2) * 100)) / 100
            ]]
        ]
    };

    case "discover_forces": {
        ["forces", ""] call FUNC(discoverForcesAndOrbat)
    };

    case "discover_orbat": {
        private _sideFilter = _params getOrDefault ["side_filter", ""];
        ["orbat", _sideFilter] call FUNC(discoverForcesAndOrbat)
    };

    case "session_control": {
        private _act = _params getOrDefault ["action", ""];
        if (_act == "save_mission") then {
            call FUNC(stashOverlayForPlay);
            do3DENAction "MissionSave";
        };
        if (_act == "start_preview") then {
            call FUNC(stashOverlayForPlay);
            do3DENAction "MissionPreview";
        };
        createHashMapFromArray [["ok", true]]
    };

    default {
        throw format ["Unknown SQF RPC method '%1'", _method];
    };
}
