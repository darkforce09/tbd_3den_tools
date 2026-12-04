#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_searchAssets.sqf
    Author: Darkforce
    Description:
        Searches CfgVehicles (scope >= 2) across all currently loaded mods for
        vehicles, aircraft, infantry, and static objects matching query, side,
        simulation, and passenger cargo capacity filters.
    Parameter(s):
        _params (HashMap): AssetsSearchRequest fields
    Returns:
        HashMap: {assets: [AssetSummary, ...]}
*/

params [["_params", createHashMap, [createHashMap]]];

private _query = toLowerANSI (_params getOrDefault ["query", ""]);
private _sideFilter = toUpperANSI (_params getOrDefault ["side", ""]);
private _simFilter = toLowerANSI (_params getOrDefault ["simulation", ""]);
private _minCargo = _params getOrDefault ["min_cargo_seats", 0];
private _limit = (_params getOrDefault ["limit", 50]) max 1 min 200;

private _sideMap = createHashMapFromArray [
    [0, "EAST"],
    [1, "WEST"],
    [2, "GUER"],
    [3, "CIV"]
];

private _assets = [];
private _classes = "getNumber (_x >> 'scope') >= 2" configClasses (configFile >> "CfgVehicles");

{
    if (count _assets >= _limit) exitWith {};

    private _cls = configName _x;
    private _disp = getText (_x >> "displayName");
    private _fac = getText (_x >> "faction");
    private _sim = toLowerANSI (getText (_x >> "simulation"));
    private _sideNum = getNumber (_x >> "side");
    private _sideStr = _sideMap getOrDefault [_sideNum, "EMPTY"];

    private _matchSide = (_sideFilter == "") || {_sideFilter == _sideStr};
    private _matchSim = (_simFilter == "") || {(_sim find _simFilter) >= 0};
    private _matchQuery = (_query == "") || {((toLowerANSI _cls) find _query) >= 0} || {((toLowerANSI _disp) find _query) >= 0} || {((toLowerANSI _fac) find _query) >= 0};

    if (_matchSide && {_matchSim} && {_matchQuery}) then {
        private _transport = getNumber (_x >> "transportSoldier");
        private _crewCnt = 0;
        private _cargoCnt = _transport;

        if (_minCargo > 0 || {_sim in ["carx", "tankx", "helicopterrtd", "helicopterx", "airplanex", "shipx"]}) then {
            _crewCnt = [_cls, false] call BIS_fnc_crewCount;
            private _totCnt = [_cls, true] call BIS_fnc_crewCount;
            _cargoCnt = (_totCnt - _crewCnt) max _transport;
        } else {
            if (_sim find "soldier" >= 0) then {
                _crewCnt = 1;
            };
        };

        if (_cargoCnt >= _minCargo) then {
            _assets pushBack (createHashMapFromArray [
                ["class_name", _cls],
                ["display_name", [_disp, _cls] select (_disp == "")],
                ["side", _sideStr],
                ["faction", _fac],
                ["simulation", _sim],
                ["max_speed_kmh", getNumber (_x >> "maxSpeed")],
                ["crew_seats", _crewCnt max 0],
                ["cargo_seats", _cargoCnt max 0]
            ]);
        };
    };
} forEach _classes;

createHashMapFromArray [["assets", _assets]]
