#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_discoverOrbat.sqf
    Author: Darkforce
    Description:
        Inspects live 3DEN placed groups and returns Sweet Markers ORBAT sidebar
        entries (side colour, NATO icon from the leader's vehicle, unit count,
        grid anchor) for editor.export_swt.
    Parameter(s):
        _params (HashMap): {side_filter: "WEST" | "EAST" | "GUER" | ""}
    Returns:
        HashMap: {orbat: [SwtOrbatEntry...]}
*/

params [["_params", createHashMap, [createHashMap]]];

private _allGroups = all3DENEntities param [1, []];
private _upperFilter = toUpperANSI (_params getOrDefault ["side_filter", ""]);
private _orbat = [];

{
    private _ldr = leader _x;
    if (!isNull _ldr) then {
        private _sStr = [side _x] call FUNC(sideToString);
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
