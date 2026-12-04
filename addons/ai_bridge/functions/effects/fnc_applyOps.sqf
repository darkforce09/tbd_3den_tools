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
private _opHandlers = createHashMapFromArray [
    ["create_entity", QFUNC(opCreateEntity)],
    ["spawn_library_composition", QFUNC(opSpawnLibraryComposition)],
    ["move_entity", QFUNC(opMoveEntity)],
    ["add_waypoint", QFUNC(opAddWaypoint)],
    ["delete_entities", QFUNC(opDeleteEntities)]
];

collect3DENHistory {
    {
        private _opMap = _x;
        private _opTag = _opMap getOrDefault ["op", ""];
        private _res = createHashMapFromArray [
            ["op", _opTag],
            ["ok", false]
        ];

        if (_opTag == "focus_camera") then {
            _res merge [[_opMap] call FUNC(focusCamera), true];
        } else {
            private _handler = _opHandlers getOrDefault [_opTag, ""];
            if (_handler == "") then {
                _res set ["error", format ["Unsupported mutation op '%1'", _opTag]];
            } else {
                [_opMap, _res] call RESOLVE_FNC(_handler);
            };
        };

        _results pushBack _res;
    } forEach _ops;
};

call FUNC(pushContext);

createHashMapFromArray [["results", _results]]
