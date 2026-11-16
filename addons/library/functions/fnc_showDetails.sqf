#include "\z\tbd_3den_tools\addons\library\script_component.hpp"
/*
    File: fnc_showDetails.sqf
    Author: Darkforce
    Description:
        Parses composition metadata (TBD_V2 header or unversioned array) and
        updates the structured text details panel.
    Parameter(s):
        _ok       (Bool):    Whether database read succeeded
        _strData  (String):  Raw composition string
        _ctrlInfo (Control): Structured text control to update
    Returns: None
*/

params ["_ok", "_strData", "_ctrlInfo"];

private _author = "Unknown";
private _date = "Unknown";
private _size = "Unknown";

if (_ok && {_strData != ""}) then {
    if (_strData == "FOLDER") then {
        _size = "Empty Folder Placeholder";
    } else {
        if (_strData select [0, 1] == "[") then {
            private _parsed = parseSimpleArray _strData;
            if (!isNil "_parsed" && {_parsed isEqualType []} && {count _parsed >= 2} && {(_parsed select 0) isEqualTo "TBD_V2"}) then {
                private _meta = _parsed select 1;
                _author = _meta select 0;
                _date = _meta select 1;
                _size = _meta select 2;
                private _fileSizeKB = (count _strData) / 1024;
                _size = format ["%1 (%2 KB)", _size, _fileSizeKB toFixed 1];
            } else {
                private _fileSizeKB = (count _strData) / 1024;
                _size = format ["Array Format (%1 KB)", _fileSizeKB toFixed 1];
            };
        } else {
            _size = "Unknown/Corrupt Data";
            private _fileSizeKB = (count _strData) / 1024;
            _author = format ["Raw Data (%1 KB)", _fileSizeKB toFixed 1];
        };
    };
};

private _html = format [
    "<t color='#888888'>Date:</t> <t color='#ffffff'>%1</t><br/><t color='#888888'>Size:</t> <t color='#ffffff'>%2</t><br/><t color='#888888'>Author:</t> <t color='#ffffff'>%3</t><br/><br/>",
    _date,
    _size,
    _author
];

_ctrlInfo ctrlSetStructuredText (parseText _html);
