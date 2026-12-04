#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_editorSetAssetMode.sqf
    Author: Darkforce
    Description:
        RPC editor_set_asset_mode: switches the 3DEN asset browser to an edit
        mode and optional submode through the 3DEN Select*Mode and
        SelectSubmode<N> actions, then verifies the resulting state.
    Parameter(s):
        _params (HashMap): EditorSetAssetModeRequest DTO
    Returns:
        HashMap: EditorSetAssetModeResponse
*/

disableSerialization;
params [["_params", createHashMap, [createHashMap]]];

private _display = findDisplay 313;
if (isNull _display) exitWith {
    createHashMapFromArray [["ok", false], ["message", "The 3DEN editor is not open"], ["submode", 0], ["tree", ""]]
};

private _mode = _params getOrDefault ["mode", "object"];
private _modeName = (toUpper (_mode select [0, 1])) + (_mode select [1]);
do3DENAction format ["Select%1Mode", _modeName];
private _submode = _params getOrDefault ["submode", -1];
if (_submode >= 0) then {
    do3DENAction format ["SelectSubmode%1", _submode + 1];
};

([_display] call FUNC(editorAssetMode)) params ["_nowMode", "_nowSub", "", "_shown"];
private _ok = _nowMode == _mode && {_submode < 0 || {_nowSub == _submode}};
private _res = createHashMapFromArray [
    ["ok", _ok],
    ["message", format ["Mode %1, submode %2, tree %3", _nowMode, _nowSub, _shown]],
    ["submode", _nowSub],
    ["tree", _shown]
];
if (_nowMode != "") then { _res set ["mode", _nowMode]; };
_res
