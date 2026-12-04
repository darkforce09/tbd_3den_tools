#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_discoverForces.sqf
    Author: Darkforce
    Description:
        Inspects live 3DEN placed vehicles and groups and returns up to 12 force
        elements per side (WEST vs EAST/GUER) for mobility.race_matrix. Empty
        vehicles are attributed to the nearest squad within 180m.
    Parameter(s):
        _params (HashMap): Unused RPC request fields
    Returns:
        HashMap: {side_a: [ForceElementInput...], side_b: [ForceElementInput...]}
*/

private _allEnts = all3DENEntities;
private _allObjs = _allEnts param [0, []];
private _allGroups = _allEnts param [1, []];

private _sideA = [];
private _sideB = [];

// 1. Placed crewed or empty tactical vehicles near friendly/enemy groups.
{
    if (!isNull _x && {(_x isKindOf "LandVehicle") || {_x isKindOf "Air"} || {_x isKindOf "Ship"}}) then {
        private _cls = typeOf _x;
        private _disp = getText (configFile >> "CfgVehicles" >> _cls >> "displayName");
        if (_disp == "") then { _disp = _cls; };
        private _p = getPosASL _x;
        private _sStr = [side _x] call FUNC(sideToString);
        if (_sStr in ["CIV", "EMPTY"]) then {
            // Attribute empty motor-pool vehicles to nearest squad within 180m.
            private _veh = _x;
            private _bestD = 180;
            {
                private _ldr = leader _x;
                if (!isNull _ldr) then {
                    private _d = _ldr distance2D _veh;
                    if (_d < _bestD) then {
                        _bestD = _d;
                        _sStr = [side _x] call FUNC(sideToString);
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
        private _sStr = [side _x] call FUNC(sideToString);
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
