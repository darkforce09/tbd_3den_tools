#include "\z\tbd_3den_tools\addons\cso\script_component.hpp"
/*
    File: fnc_generateSpawnScript.sqf
    Author: Darkforce
    Description:
        Generates a standalone SQF script for spawning serialized simple objects
        at mission start without requiring the mod on clients/servers.
    Parameter(s):
        _dataArray (Array):  Serialized object array from fn_serializeObjects
        _varName   (String): Optional variable name for the spawned array
        _exportRaw (Bool):   When true, returns only the raw array literal
    Returns:
        String: Generated SQF script text
*/

params [
    ["_dataArray", [], [[]]],
    ["_varName", "", [""]],
    ["_exportRaw", false, [false]]
];

private _br = toString [13, 10];
private _parts = [];

if (!_exportRaw) then {
    _parts pushBack (
        "if (isNil 'TBD_fnc_spawnSimpleObjects') then {" + _br
        + " TBD_fnc_spawnSimpleObjects = {" + _br
        + "  params ['_data'];" + _br
        + "  private _spawnedObjects = [];" + _br
        + "  {" + _br
        + "   _x params ['_class', '_path', '_pos', '_dir', '_vec', '_tex', '_scale', '_align', '_super', '_local'];" + _br
        + "   if (_pos isEqualType '') then { _pos = parseSimpleArray _pos; };" + _br
        + "   private _obj = [[_class, _path], _pos, _dir, _align, _super, _local] call BIS_fnc_createSimpleObject;" + _br
        + "   _obj setVectorDirAndUp _vec;" + _br
        + "   _obj setObjectScale _scale;" + _br
        + "   { if (_x != '') then { _obj setObjectTexture [_forEachIndex, _x]; }; } forEach _tex;" + _br
        + "   _spawnedObjects pushBack _obj;" + _br
        + "  } forEach _data;" + _br
        + "  _spawnedObjects" + _br
        + " };" + _br
        + "};"
    );
    _parts pushBack "";

    _parts pushBack "_soData = [";
    private _lastIdx = (count _dataArray) - 1;
    {
        private _comma = [",", ""] select (_forEachIndex == _lastIdx);
        _parts pushBack (str _x + _comma);
    } forEach _dataArray;
    _parts pushBack "];";

    _parts pushBack "";
    if (_varName == "") then {
        _varName = format ["CSO_Objects_%1", floor (random 10000)];
    };
    _parts pushBack format ["%1 = [_soData] call TBD_fnc_spawnSimpleObjects;", _varName];
} else {
    _parts pushBack (str _dataArray);
};

_parts joinString _br
