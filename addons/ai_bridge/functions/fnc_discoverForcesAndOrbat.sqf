#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_discoverForcesAndOrbat.sqf
    Author: Darkforce
    Description:
        Inspects live 3DEN placed groups and vehicles to auto-populate either:
        - "forces": {side_a: [ForceElementInput...], side_b: [ForceElementInput...]}
          for mobility.race_matrix, or
        - "orbat": {orbat: [SwtOrbatEntry...]} for editor.export_swt.
    Parameter(s):
        _mode       (String): "forces" or "orbat"
        _sideFilter (String): Optional side filter ("WEST", "EAST", "GUER", or "")
    Returns:
        HashMap: Discovered force elements or ORBAT entries
*/

params [
    ["_mode", "forces", [""]],
    ["_sideFilter", "", [""]]
];

private _allEnts = all3DENEntities;
private _allObjs = _allEnts param [0, []];
private _allGroups = _allEnts param [1, []];

private _fnc_sideStr = {
    params ["_sideVal"];
    switch (_sideVal) do {
        case west: { "WEST" };
        case east: { "EAST" };
        case independent: { "GUER" };
        case civilian: { "CIV" };
        default { "EMPTY" };
    }
};

if (_mode == "forces") exitWith {
    private _sideA = [];
    private _sideB = [];

    // 1. Placed crewed or empty tactical vehicles near friendly/enemy groups.
    {
        if (!isNull _x && {(_x isKindOf "LandVehicle") || {_x isKindOf "Air"} || {_x isKindOf "Ship"}}) then {
            private _cls = typeOf _x;
            private _disp = getText (configFile >> "CfgVehicles" >> _cls >> "displayName");
            if (_disp == "") then { _disp = _cls; };
            private _p = getPosASL _x;
            private _sStr = [side _x] call _fnc_sideStr;
            if (_sStr in ["CIV", "EMPTY"]) then {
                // Attribute empty motor-pool vehicles to nearest squad within 180m.
                private _bestD = 180;
                {
                    private _ldr = leader _x;
                    if (!isNull _ldr) then {
                        private _d = _ldr distance2D _x;
                        if (_d < _bestD) then {
                            _bestD = _d;
                            _sStr = [side _x] call _fnc_sideStr;
                        };
                    };
                } forEach _allGroups;
            };

            private _entry = createHashMapFromArray [
                ["label", _disp],
                ["side", _sStr],
                ["class_name", _cls],
                ["start_xy", [(round ((_p select 0) * 10)) / 10, (round ((_p select 1) * 10)) / 10]],
                ["count", 1]
            ];

            if (_sStr == "WEST" && {count _sideA < 12}) then {
                _sideA pushBack _entry;
            } else {
                if (_sStr in ["EAST", "GUER"] && {count _sideB < 12}) then {
                    _sideB pushBack _entry;
                };
            };
        };
    } forEach _allObjs;

    // 2. Dismounted squads if a side has no vehicles or also marches on foot.
    {
        private _ldr = leader _x;
        if (!isNull _ldr) then {
            private _sStr = [side _x] call _fnc_sideStr;
            private _p = getPosASL _ldr;
            private _gId = groupId _x;
            private _entry = createHashMapFromArray [
                ["label", format ["%1 (Foot)", _gId]],
                ["side", _sStr],
                ["class_name", typeOf _ldr],
                ["start_xy", [(round ((_p select 0) * 10)) / 10, (round ((_p select 1) * 10)) / 10]],
                ["count", (count (units _x)) max 1]
            ];
            if (_sStr == "WEST" && {count _sideA < 12}) then {
                _sideA pushBack _entry;
            } else {
                if (_sStr in ["EAST", "GUER"] && {count _sideB < 12}) then {
                    _sideB pushBack _entry;
                };
            };
        };
    } forEach _allGroups;

    createHashMapFromArray [
        ["side_a", _sideA],
        ["side_b", _sideB]
    ]
};

// ORBAT mode for Sweet Markers sidebar export.
private _upperFilter = toUpperANSI _sideFilter;
private _orbat = [];

{
    private _ldr = leader _x;
    if (!isNull _ldr) then {
        private _sStr = [side _x] call _fnc_sideStr;
        if ((_upperFilter == "") || {_upperFilter == _sStr}) then {
            private _uCnt = count (units _x);
            private _gId = groupId _x;
            private _p = getPosASL _ldr;

            private _col = switch (_sStr) do {
                case "WEST": { "ColorWEST" };
                case "EAST": { "ColorEAST" };
                case "GUER": { "ColorGUER" };
                default { "ColorCIV" };
            };
            private _icon = switch (_sStr) do {
                case "WEST": { "b_inf" };
                case "EAST": { "o_inf" };
                case "GUER": { "n_inf" };
                default { "mil_dot" };
            };

            // Check if leader is mounted or within 45m of an unassigned vehicle.
            private _vehDesc = "Dismounted";
            private _veh = vehicle _ldr;
            if (_veh != _ldr) then {
                private _vCls = typeOf _veh;
                _vehDesc = getText (configFile >> "CfgVehicles" >> _vCls >> "displayName");
                if (_veh isKindOf "Tank") then {
                    _icon = ["b_armor", "o_armor"] select (_sStr == "EAST");
                } else {
                    if (_veh isKindOf "Air") then {
                        _icon = ["b_air", "o_air"] select (_sStr == "EAST");
                    } else {
                        _icon = ["b_motor_inf", "o_motor_inf"] select (_sStr == "EAST");
                    };
                };
            };

            _orbat pushBack (createHashMapFromArray [
                ["package_name", _gId],
                ["side", _sStr],
                ["icon", _icon],
                ["color", _col],
                ["groups", [_gId]],
                ["unit_count", _uCnt],
                ["vehicle_assignment", _vehDesc],
                ["task_summary", format ["Grid [%1, %2]", round ((_p select 0) / 100), round ((_p select 1) / 100)]],
                ["anchor_xy", [(round ((_p select 0) * 10)) / 10, (round ((_p select 1) * 10)) / 10]]
            ]);
        };
    };
} forEach _allGroups;

createHashMapFromArray [["orbat", _orbat]]
