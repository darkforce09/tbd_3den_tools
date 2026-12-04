#include "\z\tbd_3den_tools\addons\cso\script_component.hpp"
/*
    File: fnc_createLogicEntity.sqf
    Author: Darkforce
    Description:
        Compacts all marked CSO objects into a Game Logic entity whose Init
        attribute spawns them as Simple Objects at mission start.
    Parameter(s):
        _rawName (String): Desired Game Logic variable/entity name
    Returns: None
*/

params [["_rawName", "", [""]]];

if (_rawName == "") exitWith {
    systemChat (localize LSTRING(Err_EnterName));
};

private _validName = [_rawName, " ", "_"] call EFUNC(main,replaceString);
private _markedObjects = call FUNC(collectSimpleObjects);

if (count _markedObjects == 0) exitWith {
    systemChat (localize LSTRING(Err_NoObjectsFound));
};

private _dataArray = [_markedObjects] call FUNC(serializeObjects);
private _textSQF = [_dataArray, _validName, false] call FUNC(generateSpawnScript);

collect3DENHistory {
    private _centerPos = screenToWorld [0.5, 0.5];
    private _logic = create3DENEntity ["Logic", "Logic", _centerPos];
    _logic set3DENAttribute ["Name", _validName];
    _logic set3DENAttribute ["Init", _textSQF];
    _logic set3DENAttribute ["description", "Simple Objects Data"];
    systemChat format [localize LSTRING(Success_CreatedLogic), _validName];
};
