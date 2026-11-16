#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_collectWorldInit.sqf
    Author: Darkforce
    Description:
        Extracts map-agnostic world metadata from the active terrain in 3DEN
        (worldSize, getTerrainInfo, 64x64 coarse elevation grid, CfgWorlds Names,
        CfgSurfaces friction classes, airports, and arterial road segments) for
        terrain.init_world.
    Parameter(s): None
    Returns:
        HashMap: WorldInitPayload structure
*/

private _wName = worldName;
private _wSize = worldSize;
if (_wSize <= 0) then {
    _wSize = 8192;
};

private _tInfo = getTerrainInfo;
private _nativeGridDim = _tInfo param [0, 0];
private _nativeCellM = _tInfo param [2, 4.0];

// 1. Sample 64x64 coarse elevation grid (centimeters ASL, South-to-North row-major).
private _coarseDim = 64;
private _coarseStep = _wSize / (_coarseDim - 1);
private _coarseElevCm = [];
for "_iy" from 0 to (_coarseDim - 1) do {
    private _sy = _iy * _coarseStep;
    for "_ix" from 0 to (_coarseDim - 1) do {
        private _sx = _ix * _coarseStep;
        _coarseElevCm pushBack (round ((getTerrainHeightASL [_sx, _sy]) * 100));
    };
};

// 2. Named settlements, hills, military installations, and keypoints from CfgWorlds >> Names.
private _locations = [];
private _namesCfg = configFile >> "CfgWorlds" >> _wName >> "Names";
if (isClass _namesCfg) then {
    {
        private _cfgId = configName _x;
        private _dispName = getText (_x >> "name");
        if (_dispName == "") then {
            _dispName = _cfgId;
        };
        private _lType = getText (_x >> "type");
        private _pos2 = getArray (_x >> "position");
        if (count _pos2 >= 2) then {
            private _lx = _pos2 select 0;
            private _ly = _pos2 select 1;
            private _lz = getTerrainHeightASL [_lx, _ly];
            _locations pushBack (createHashMapFromArray [
                ["config_id", _cfgId],
                ["name", _dispName],
                ["kind", _lType],
                ["pos_xy_asl", [
                    (round (_lx * 10)) / 10,
                    (round (_ly * 10)) / 10,
                    (round (_lz * 10)) / 10
                ]],
                ["radius_a_m", getNumber (_x >> "radiusA")],
                ["radius_b_m", getNumber (_x >> "radiusB")]
            ]);
        };
    } forEach ("true" configClasses _namesCfg);
};

// 3. Modset CfgSurfaces physics table (capped at 250 entries so surf_idx fits in u8 with 255 = water).
private _surfaces = [
    createHashMapFromArray [
        ["name", "default_ground"],
        ["rough", 0.09],
        ["max_speed_coef", 0.85],
        ["mu_lat", 0.72],
        ["is_water", false]
    ]
];
private _surfLookup = createHashMap;
private _surfClasses = "true" configClasses (configFile >> "CfgSurfaces");
{
    if (count _surfaces >= 250) exitWith {};
    private _sName = configName _x;
    private _filesPat = toLowerANSI (getText (_x >> "files"));
    if (_filesPat != "" || {isNumber (_x >> "rough")}) then {
        private _rough = getNumber (_x >> "rough");
        if (_rough <= 0) then { _rough = 0.08; };
        private _maxCoef = getNumber (_x >> "maxSpeedCoef");
        if (_maxCoef <= 0) then { _maxCoef = 0.88; };
        private _muLat = (1.0 - (_rough * 1.8)) max 0.52 min 0.98;
        private _idx = count _surfaces;
        _surfaces pushBack (createHashMapFromArray [
            ["name", _sName],
            ["rough", (round (_rough * 1000)) / 1000],
            ["max_speed_coef", (round (_maxCoef * 1000)) / 1000],
            ["mu_lat", (round (_muLat * 1000)) / 1000],
            ["is_water", false]
        ]);
        _surfLookup set [toLowerANSI ("#" + _sName), _idx];
        private _cleanFiles = (_filesPat splitString "*?") param [0, ""];
        if (_cleanFiles != "") then {
            _surfLookup set ["#" + _cleanFiles, _idx];
        };
    };
} forEach _surfClasses;
uiNamespace setVariable [QGVAR(surfaceLookup), _surfLookup];
uiNamespace setVariable [QGVAR(surfaceList), _surfaces];

// 4. Primary and secondary airfields from CfgWorlds.
private _airports = [];
private _worldCfg = configFile >> "CfgWorlds" >> _wName;
private _ilsPos = getArray (_worldCfg >> "ilsPosition");
if (count _ilsPos >= 2 && {((_ilsPos select 0) > 1) || {(_ilsPos select 1) > 1}}) then {
    private _ilsDir = getArray (_worldCfg >> "ilsDirection");
    private _hdg = if (count _ilsDir >= 3) then {
        ((-(_ilsDir select 0)) atan2 (-(_ilsDir select 2))) mod 360
    } else {
        0
    };
    if (_hdg < 0) then { _hdg = _hdg + 360; };
    private _ax = _ilsPos select 0;
    private _ay = _ilsPos select 1;
    _airports pushBack (createHashMapFromArray [
        ["name", format ["%1 Main Airfield", _wName]],
        ["pos_xy_asl", [_ax, _ay, getTerrainHeightASL [_ax, _ay]]],
        ["heading_deg", (round (_hdg * 10)) / 10]
    ]);
};

private _secAirCfg = _worldCfg >> "SecondaryAirports";
if (isClass _secAirCfg) then {
    {
        private _sPos = getArray (_x >> "ilsPosition");
        if (count _sPos >= 2 && {((_sPos select 0) > 1) || {(_sPos select 1) > 1}}) then {
            private _sDir = getArray (_x >> "ilsDirection");
            private _sHdg = if (count _sDir >= 3) then {
                ((-(_sDir select 0)) atan2 (-(_sDir select 2))) mod 360
            } else {
                0
            };
            if (_sHdg < 0) then { _sHdg = _sHdg + 360; };
            private _sx = _sPos select 0;
            private _sy = _sPos select 1;
            _airports pushBack (createHashMapFromArray [
                ["name", configName _x],
                ["pos_xy_asl", [_sx, _sy, getTerrainHeightASL [_sx, _sy]]],
                ["heading_deg", (round (_sHdg * 10)) / 10]
            ]);
        };
    } forEach ("true" configClasses _secAirCfg);
};

// 5. Sample major arterial roads & bridges near major cities so map_digest has road corridors immediately.
private _arterialRoads = [];
private _seenRoads = createHashMap;
private _seedCities = _locations select { (_x getOrDefault ["kind", ""]) in ["NameCityCapital", "NameCity"] };
if (count _seedCities > 12) then {
    _seedCities = _seedCities select [0, 12];
};
{
    private _cPos = _x getOrDefault ["pos_xy_asl", [0, 0, 0]];
    private _near = [_cPos select 0, _cPos select 1, 0] nearRoads 650;
    {
        if (count _arterialRoads >= 240) exitWith {};
        private _rKey = str _x;
        if (!(_rKey in _seenRoads)) then {
            _seenRoads set [_rKey, true];
            (getRoadInfo _x) params [
                ["_mapType", "", [""]],
                ["_rWidth", 6, [0]],
                ["_isPed", false, [false]],
                "",
                "",
                "",
                ["_begPos", [0, 0, 0], [[]]],
                ["_endPos", [0, 0, 0], [[]]],
                ["_isBridge", false, [false]]
            ];
            if (!_isPed && {(_mapType in ["MAIN ROAD", "ROAD"]) || {_isBridge}}) then {
                _arterialRoads pushBack (createHashMapFromArray [
                    ["road_type", _mapType],
                    ["width_m", (round (_rWidth * 10)) / 10],
                    ["is_bridge", _isBridge],
                    ["beg_xy_asl", [
                        (round ((_begPos select 0) * 10)) / 10,
                        (round ((_begPos select 1) * 10)) / 10,
                        (round ((_begPos select 2) * 10)) / 10
                    ]],
                    ["end_xy_asl", [
                        (round ((_endPos select 0) * 10)) / 10,
                        (round ((_endPos select 1) * 10)) / 10,
                        (round ((_endPos select 2) * 10)) / 10
                    ]]
                ]);
            };
        };
    } forEach _near;
} forEach _seedCities;

createHashMapFromArray [
    ["world_name", _wName],
    ["world_size_m", _wSize],
    ["native_grid_dim", _nativeGridDim],
    ["native_cell_m", _nativeCellM],
    ["coarse_grid_dim", _coarseDim],
    ["coarse_elev_cm", _coarseElevCm],
    ["locations", _locations],
    ["surfaces", _surfaces],
    ["airports", _airports],
    ["arterial_roads", _arterialRoads]
]
