#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_attributesList.sqf
    Author: Darkforce
    Description:
        RPC attributes_list: lists the mission sections and entity types that
        have Cfg3DEN attribute categories and, for a scope, every category with
        its attributes and current values. Entity scopes read the given or
        first selected entity and skip attributes that do not apply to it;
        modules add their CfgVehicles Attributes as a "Module" category.
    Parameter(s):
        _params (HashMap): AttributesListRequest DTO
    Returns:
        HashMap: AttributesListResponse
*/

params [["_params", createHashMap, [createHashMap]]];

private _hasCategories = "isClass (_x >> 'AttributeCategories')";
private _missionScopes = (_hasCategories configClasses (configFile >> "Cfg3DEN" >> "Mission")) apply {configName _x};
private _entityScopes = (_hasCategories configClasses (configFile >> "Cfg3DEN")) apply {configName _x};
private _scope = _params getOrDefault ["scope", ""];
private _res = createHashMapFromArray [
    ["mission_scopes", _missionScopes], ["entity_scopes", _entityScopes],
    ["scope", _scope], ["categories", []]
];
if (_scope == "") exitWith { _res };

private _isMission = (_missionScopes findIf {_x == _scope}) >= 0;
if (!_isMission && {(_entityScopes findIf {_x == _scope}) < 0}) exitWith {
    _res set ["message", format ["Unknown scope '%1'", _scope]];
    _res
};

private _target = _scope;
private _sources = [];
if (_isMission) then {
    _sources pushBack [configFile >> "Cfg3DEN" >> "Mission" >> _scope >> "AttributeCategories", ""];
} else {
    private _entityId = _params getOrDefault ["entity_id", -1];
    private _ents = [_scope, [[], [_entityId]] select (_entityId >= 0)] call FUNC(resolveAttributeTargets);
    _target = _ents param [0, objNull];
    if (_ents isEqualTo []) then {
        _res set ["message", format ["No %1 selected; listing attributes without values", _scope]];
    } else {
        _res set ["entity_id", get3DENEntityID _target];
    };
    _sources pushBack [configFile >> "Cfg3DEN" >> _scope >> "AttributeCategories", ""];
    if (_target isEqualType objNull && {!isNull _target}) then {
        private _moduleAttrs = configOf _target >> "Attributes";
        if (isClass _moduleAttrs) then { _sources pushBack [_moduleAttrs, typeOf _target]; };
    };
};
private _hasTarget = _isMission || {"entity_id" in _res};

private _categories = [];
{
    _x params ["_cfg", "_prefix"];
    private _groups = if (_prefix == "") then {
        ("true" configClasses _cfg) apply { [configName _x, getText (_x >> "displayName"), "true" configClasses (_x >> "Attributes")] }
    } else {
        [["Module", getText (configFile >> "CfgVehicles" >> _prefix >> "displayName"), "true" configClasses _cfg]]
    };
    {
        _x params ["_catClass", "_catName", "_attrCfgs"];
        private _attrs = [];
        {
            private _entry = [_x, _prefix] call FUNC(describeAttribute);
            if (_hasTarget) then {
                private _read = [_target, _entry get "property", _isMission] call FUNC(readAttributeValue);
                if (_read isNotEqualTo []) then {
                    _entry set ["value", _read select 0];
                    _attrs pushBack _entry;
                };
            } else {
                _attrs pushBack _entry;
            };
        } forEach _attrCfgs;
        if (_attrs isNotEqualTo []) then {
            _categories pushBack createHashMapFromArray [["class_name", _catClass], ["display_name", _catName], ["attributes", _attrs]];
        };
    } forEach _groups;
} forEach _sources;

_res set ["categories", _categories];
_res
