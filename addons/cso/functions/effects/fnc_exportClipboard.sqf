#include "\z\tbd_3den_tools\addons\cso\script_component.hpp"
/*
    File: fnc_exportClipboard.sqf
    Author: Darkforce
    Description:
        Serializes all objects marked with "CSObject" and copies the generated
        SQF spawn script (or raw array) to the system clipboard.
    Parameter(s):
        _customVarName (String): Variable name for the generated spawn array
        _exportRaw     (Bool):   True to copy raw array literal only
    Returns: None
*/

params [
    ["_customVarName", "", [""]],
    ["_exportRaw", false, [false]]
];

private _markedObjects = call FUNC(collectSimpleObjects);
if (count _markedObjects == 0) exitWith {
    systemChat (localize LSTRING(Err_NoObjectsFound));
};

private _dataArray = [_markedObjects] call FUNC(serializeObjects);
private _textSQF = [_dataArray, _customVarName, _exportRaw] call FUNC(generateSpawnScript);

copyToClipboard _textSQF;
private _modeLabel = ["Full Code", "Raw Data"] select _exportRaw;
systemChat format [localize LSTRING(Clipboard_Copied), count _markedObjects, _modeLabel];
