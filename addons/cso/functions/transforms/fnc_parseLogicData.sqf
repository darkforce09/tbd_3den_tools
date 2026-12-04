#include "\z\tbd_3den_tools\addons\cso\script_component.hpp"
/*
    File: fnc_parseLogicData.sqf
    Author: Darkforce
    Description:
        Extracts the serialized "_soData = [...];" array from a CSO Game Logic
        entity's Init attribute code.
    Parameter(s):
        _initCode (String): Init attribute string of the Game Logic
    Returns:
        Array: Parsed serialized object records, or [] if absent/invalid
*/

params [["_initCode", "", [""]]];

if (_initCode == "") exitWith { [] };

private _startIndex = _initCode find "_soData = [";
if (_startIndex == -1) exitWith { [] };

private _tail = _initCode select [_startIndex];
private _endIndex = _tail find "];";
if (_endIndex == -1) exitWith { [] };

private _statement = _tail select [0, _endIndex + 2];
private _eqIndex = _statement find "=";
private _arrayLiteral = _statement select [_eqIndex + 1];
_arrayLiteral = [_arrayLiteral, ";", ""] call EFUNC(main,replaceString);

private _parsed = parseSimpleArray _arrayLiteral;
if (isNil "_parsed" || {!(_parsed isEqualType [])}) exitWith { [] };

_parsed
