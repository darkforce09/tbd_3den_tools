#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_settingsClose.sqf
    Author: Darkforce
    Description:
        RPC settings_close: confirms (OK, IDC 1) or cancels (IDC 2) the open
        options display of a category through its own buttons, so the engine
        applies or discards the edited values.
    Parameter(s):
        _params (HashMap): {category, apply}
    Returns:
        HashMap: {ok, message}
*/

disableSerialization;
params [["_params", createHashMap, [createHashMap]]];

private _class = ([_params getOrDefault ["category", ""]] call FUNC(settingsCategoryInfo)) select 0;
private _display = findDisplay getNumber (configFile >> _class >> "idd");
if (isNull _display) exitWith {
    createHashMapFromArray [["ok", false], ["message", format ["%1 is not open", _class]]]
};

private _apply = _params getOrDefault ["apply", false];
private _tbdResult = createHashMapFromArray [["ok", true], ["message", format ["Pressed %1 on %2", ["Cancel", "OK"] select _apply, _class]]];
ctrlActivate (_display displayCtrl ([2, 1] select _apply));
_tbdResult
