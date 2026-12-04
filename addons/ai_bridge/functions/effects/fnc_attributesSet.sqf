#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_attributesSet.sqf
    Author: Darkforce
    Description:
        RPC attributes_set: writes already-validated attribute values to the
        mission section (set3DENMissionAttributes) or to the given/selected
        entities (set3DENAttribute) inside one collect3DENHistory step, then
        re-reads every value to verify it.
    Parameter(s):
        _params (HashMap): {scope, entity_ids, values: [{property, value}], history_title}
    Returns:
        HashMap: AttributesSetResponse
*/

params [["_params", createHashMap, [createHashMap]]];

private _scope = _params getOrDefault ["scope", ""];
private _changes = _params getOrDefault ["values", []];
private _isMission = isClass (configFile >> "Cfg3DEN" >> "Mission" >> _scope);
private _targets = if (_isMission) then { [_scope] } else { [_scope, _params getOrDefault ["entity_ids", []]] call FUNC(resolveAttributeTargets) };

if (_targets isEqualTo []) exitWith {
    createHashMapFromArray [["ok", false], ["results", _changes apply {
        createHashMapFromArray [["property", _x get "property"], ["ok", false], ["message", format ["No %1 selected or found", _scope]]]
    }]]
};

private _before = _targets apply { private _t = _x; _changes apply { [_t, _x get "property", _isMission] call FUNC(readAttributeValue) } };

// Coerce each value to the attribute's current type (edit boxes deliver numbers as text,
// checkbox numbers as 0/1), taken from the first target.
{
    private _current = ((_before select 0) select _forEachIndex) param [0, nil];
    private _value = _x get "value";
    if (!isNil "_current") then {
        if (_current isEqualType 0 && {_value isEqualType ""}) then { _x set ["value", parseNumber _value]; };
        if (_current isEqualType true && {_value isEqualType 0}) then { _x set ["value", _value != 0]; };
        if (_current isEqualType "" && {_value isEqualType 0}) then { _x set ["value", str _value]; };
    };
} forEach _changes;

collect3DENHistory {
    if (_isMission) then {
        set3DENMissionAttributes (_changes apply { [_scope, _x get "property", _x get "value"] });
    } else {
        {
            private _target = _x;
            { _target set3DENAttribute [_x get "property", _x get "value"]; } forEach _changes;
        } forEach _targets;
    };
};

private _results = [];
{
    private _target = _x;
    private _targetIdx = _forEachIndex;
    {
        private _wanted = _x get "value";
        private _after = [_target, _x get "property", _isMission] call FUNC(readAttributeValue);
        private _ok = [_after param [0, nil], _wanted] call FUNC(valuesMatch);
        private _entry = createHashMapFromArray [
            ["property", _x get "property"],
            ["ok", _ok],
            ["before", (_before select _targetIdx select _forEachIndex) param [0, nil]],
            ["after", _after param [0, nil]]
        ];
        if (!_ok) then { _entry set ["message", "Value read back differs from the value written"]; };
        if (!_isMission) then { _entry set ["entity_id", get3DENEntityID _target]; };
        _results pushBack _entry;
    } forEach _changes;
} forEach _targets;

call FUNC(pushContext);
createHashMapFromArray [["ok", (_results findIf {!(_x get "ok")}) < 0], ["results", _results]]
