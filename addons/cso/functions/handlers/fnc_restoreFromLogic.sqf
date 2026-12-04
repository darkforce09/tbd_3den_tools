#include "\z\tbd_3den_tools\addons\cso\script_component.hpp"
/*
    File: fnc_restoreFromLogic.sqf
    Author: Darkforce
    Description:
        Restores a selected CSO Game Logic entity back into editable 3DEN objects.
    Parameter(s): None
    Returns: None
*/

private _selected = get3DENSelected "Logic";
if (count _selected == 0) exitWith {
    systemChat (localize LSTRING(Err_SelectLogic));
};

private _logic = _selected select 0;
private _logicName = (_logic get3DENAttribute "Name") select 0;
if (isNil "_logicName" || {_logicName == ""}) then {
    _logicName = "TBD_Restored_Group";
};

private _initCode = (_logic get3DENAttribute "Init") select 0;
private _soData = [_initCode] call FUNC(parseLogicData);
if (count _soData == 0) exitWith {
    systemChat (localize LSTRING(Err_CorruptData));
};

[_soData, _logicName] call FUNC(restoreObjects);
