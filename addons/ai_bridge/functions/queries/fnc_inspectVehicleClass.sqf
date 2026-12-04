#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_inspectVehicleClass.sqf
    Author: Darkforce
    Description:
        Extracts real-time vehicle, aircraft, or infantry physics and dimension
        parameters from configFile >> CfgVehicles and zero-frame simple-object
        boundingBoxReal inspection for any loaded modset class.
    Parameter(s):
        _params (HashMap): {class_name: String} (defaults to B_MRAP_01_F)
    Returns:
        HashMap: VehiclePhysicsSpec structure
*/

params [["_params", createHashMap, [createHashMap]]];

private _className = _params getOrDefault ["class_name", "B_MRAP_01_F"];

private _cache = CACHE("vehicleSpec");
private _cached = _cache get _className;
if (!isNil "_cached" && {_cached isEqualType createHashMap}) exitWith { _cached };

private _cfg = configFile >> "CfgVehicles" >> _className;
if (!isClass _cfg) exitWith {
    createHashMapFromArray [
        ["class_name", _className],
        ["display_name", _className],
        ["simulation", "carx"],
        ["max_speed_kmh", 120],
        ["engine_power_kw", 180],
        ["peak_torque_nm", 550],
        ["mass_kg", 3400],
        ["terrain_coef", 1.45],
        ["hull_width_m", 2.3],
        ["hull_length_m", 5.1],
        ["hull_height_m", 2.2],
        ["rotor_radius_m", 0],
        ["amphibious", false],
        ["crew_seats", 2],
        ["cargo_seats", 4]
    ]
};

private _dispName = getText (_cfg >> "displayName");
if (_dispName == "") then { _dispName = _className; };
private _sim = toLowerANSI (getText (_cfg >> "simulation"));
if (_sim == "") then { _sim = "carx"; };

private _maxSpeed = getNumber (_cfg >> "maxSpeed");
if (_maxSpeed <= 0) then {
    _maxSpeed = [100, 18] select ((_sim find "soldier") >= 0);
};
private _engPower = getNumber (_cfg >> "enginePower");
private _peakTorque = getNumber (_cfg >> "peakTorque");
private _terrainCoef = if (isNumber (_cfg >> "terrainCoef")) then {
    getNumber (_cfg >> "terrainCoef")
} else {
    [1.5, 0] select ((_sim find "tank") >= 0)
};
private _amphibious = (getNumber (_cfg >> "canFloat")) > 0;

// Compute mass from PhysX Wheels sprungMass sum, RotorLib weight, or top-level mass.
private _massKg = getNumber (_cfg >> "mass");
if (_massKg <= 50 && {isClass (_cfg >> "Wheels")}) then {
    private _wheelSum = 0;
    {
        _wheelSum = _wheelSum + (getNumber (_x >> "sprungMass"));
    } forEach ("true" configClasses (_cfg >> "Wheels"));
    if (_wheelSum > 80) then {
        _massKg = _wheelSum;
    };
};
if (_massKg <= 50 && {isClass (_cfg >> "RotorLibHelicopterProperties")}) then {
    _massKg = getNumber (_cfg >> "RotorLibHelicopterProperties" >> "weight");
};
if (_massKg <= 50) then {
    _massKg = switch (true) do {
        case (_sim find "soldier" >= 0): { 95 };
        case (_sim find "tank" >= 0): { 18500 };
        case (_sim find "heli" >= 0): { 8500 };
        default { 3600 };
    };
};

// Seating counts via BIS_fnc_crewCount (total seats vs non-cargo crew seats).
private _crewSeats = [_className, false] call BIS_fnc_crewCount;
private _totalSeats = [_className, true] call BIS_fnc_crewCount;
private _cargoSeats = (_totalSeats - _crewSeats) max (getNumber (_cfg >> "transportSoldier"));

// Exact hull & rotor dimensions via a transient simple object immediately deleted in the same frame.
private _hullW = 2.4;
private _hullL = 5.4;
private _hullH = 2.3;
private _rotorR = 0.0;

private _modelPath = getText (_cfg >> "model");
if (_modelPath != "") then {
    if ((_modelPath select [0, 1]) == "\") then {
        _modelPath = _modelPath select [1];
    };
    if ((toLowerANSI _modelPath) find ".p3d" < 0) then {
        _modelPath = _modelPath + ".p3d";
    };
    private _tmpObj = createSimpleObject [_modelPath, [0, 0, 15000], true];
    if (!isNull _tmpObj) then {
        private _bb = 0 boundingBoxReal _tmpObj;
        deleteVehicle _tmpObj;
        _bb params ["_bMin", "_bMax"];
        private _dx = abs ((_bMax select 0) - (_bMin select 0));
        private _dy = abs ((_bMax select 1) - (_bMin select 1));
        private _dz = abs ((_bMax select 2) - (_bMin select 2));
        if (_dx > 0.2 && {_dy > 0.2}) then {
            if (_sim find "heli" >= 0) then {
                _rotorR = ((_dx max _dy) * 0.5) max 4.5;
                _hullW = (_dx min _dy) min 4.8;
                _hullL = _dx max _dy;
                _hullH = _dz max 2.5;
            } else {
                _hullW = _dx min _dy;
                _hullL = _dx max _dy;
                _hullH = _dz max 1.2;
            };
        };
    };
};

private _spec = createHashMapFromArray [
    ["class_name", _className],
    ["display_name", _dispName],
    ["simulation", _sim],
    ["max_speed_kmh", (round (_maxSpeed * 10)) / 10],
    ["engine_power_kw", (round (_engPower * 10)) / 10],
    ["peak_torque_nm", (round (_peakTorque * 10)) / 10],
    ["mass_kg", (round (_massKg * 10)) / 10],
    ["terrain_coef", (round (_terrainCoef * 100)) / 100],
    ["hull_width_m", (round (_hullW * 100)) / 100],
    ["hull_length_m", (round (_hullL * 100)) / 100],
    ["hull_height_m", (round (_hullH * 100)) / 100],
    ["rotor_radius_m", (round (_rotorR * 100)) / 100],
    ["amphibious", _amphibious],
    ["crew_seats", _crewSeats max 0],
    ["cargo_seats", _cargoSeats max 0]
];

_cache set [_className, _spec];

_spec
