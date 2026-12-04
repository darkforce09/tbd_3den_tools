#include "\z\tbd_3den_tools\addons\library\script_component.hpp"
#include "\z\tbd_3den_tools\addons\library\ui\idcs.hpp"
/*
    File: fnc_commitSave.sqf
    Author: Darkforce
    Description:
        Serializes currently selected 3DEN entities (or imports a selected CSO
        Game Logic) into a TBD_V2 packet and writes it to SQLite.
    Parameter(s):
        _display   (Display): Active TBD_Library_Dialog display
        _finalName (String):  Normalized library path
    Returns: None
*/

params [
    ["_display", displayNull, [displayNull]],
    ["_finalName", "", [""]]
];

private _allSelected = (get3DENSelected "object")
    + (get3DENSelected "logic")
    + (get3DENSelected "trigger")
    + (get3DENSelected "marker")
    + (get3DENSelected "waypoint");

private _data = [];
private _imported = false;

if (count _allSelected == 1 && {(_allSelected select 0) isEqualType objNull} && {(_allSelected select 0) isKindOf "Logic"}) then {
    private _logic = _allSelected select 0;
    private _initCode = (_logic get3DENAttribute "Init") select 0;
    if (!isNil "_initCode") then {
        private _parsed = [_initCode] call EFUNC(cso,parseLogicData);
        if (count _parsed > 0) then {
            _data = _parsed;
            systemChat (localize LSTRING(ImportedLogic));
            _imported = true;
        };
    };
};

if (!_imported && {count _allSelected > 0}) then {
    _data = [_allSelected] call EFUNC(cso,serializeObjects);
};

if (count _data == 0) exitWith {
    systemChat (localize LSTRING(Err_InvalidSelection));
};

private _author = profileName;
private _sysTime = systemTime;
private _y = _sysTime select 0;
private _m = _sysTime select 1;
private _d = _sysTime select 2;
private _dateStr = format [
    "%1-%2-%3",
    _y,
    if (_m < 10) then { "0" + str _m } else { _m },
    if (_d < 10) then { "0" + str _d } else { _d }
];

private _sizeStr = format ["%1 Objects", count _data];
private _meta = [_author, _dateStr, _sizeStr];
private _savePacket = ["TBD_V2", _meta, _data];
private _strData = str _savePacket;

(["write", _finalName, _strData] call FUNC(database)) params ["_ok", "", "_errMsg"];
if (_ok) then {
    systemChat (localize LSTRING(Msg_Saved));
} else {
    systemChat format [localize LSTRING(Msg_SaveError), _errMsg];
};

if (!isNull _display) then {
    [_display] call FUNC(refreshTree);
    (_display displayCtrl IDC_TBD_LIBRARY_INPUT_NAME) ctrlSetText "";
};
