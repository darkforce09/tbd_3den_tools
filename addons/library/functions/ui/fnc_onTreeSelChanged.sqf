#include "\z\tbd_3den_tools\addons\library\script_component.hpp"
#include "\z\tbd_3den_tools\addons\library\ui\idcs.hpp"
/*
    File: fnc_onTreeSelChanged.sqf
    Author: Darkforce
    Description:
        Updates the details panel and name fields when the selected tree item changes.
    Parameter(s):
        _ctrlTree (Control): Tree control
        _path     (Array):   Selected tree index path
    Returns: None
*/

params ["_ctrlTree", "_path"];

private _text = _ctrlTree tvText _path;
private _display = ctrlParent _ctrlTree;
private _ctrlInfo = _display displayCtrl IDC_TBD_LIBRARY_DETAILS_INFO;
private _ctrlName = _display displayCtrl IDC_TBD_LIBRARY_DETAILS_NAME;
private _ctrlInput = _display displayCtrl IDC_TBD_LIBRARY_INPUT_NAME;

_ctrlName ctrlSetText _text;
_ctrlInput ctrlSetText _text;

private _dataKey = _ctrlTree tvData _path;

if (_dataKey find "FOLDER:" == 0) then {
    private _html = "<t color='#cccccc'>Folder Selection</t><br/><t size='0.9' color='#888888'>Contains compositions.</t>";
    _ctrlInfo ctrlSetStructuredText (parseText _html);
} else {
    (["read", _dataKey] call FUNC(database)) params ["_ok", "_strData"];
    [_ok, _strData, _ctrlInfo] call FUNC(showDetails);
};
