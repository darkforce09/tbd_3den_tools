#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_collectToolConfigs.sqf
    Author: Darkforce
    Description:
        Reads every external mod AI tool declared as a subclass of
        configFile >> "CfgTBDTools". Each class supplies description, function,
        optional inputSchema (JSON string) or inputSchemaFile (path read with
        loadFile; wins over inputSchema) and optional timeout (seconds).
    Parameter(s): None
    Returns:
        Array: [[name, description, schemaJson, functionName, timeout, source], ...]
*/

private _out = [];
{
    private _cfg = _x;
    private _schema = getText (_cfg >> "inputSchema");
    private _schemaFile = getText (_cfg >> "inputSchemaFile");
    if (_schemaFile != "") then {
        _schema = loadFile _schemaFile;
    };
    private _timeout = if (isNumber (_cfg >> "timeout")) then {
        getNumber (_cfg >> "timeout")
    } else {
        10
    };
    private _addons = configSourceAddonList _cfg;
    private _source = format ["CfgTBDTools >> %1 (%2)", configName _cfg, ["?", _addons select 0] select (_addons isNotEqualTo [])];
    _out pushBack [
        configName _cfg,
        getText (_cfg >> "description"),
        _schema,
        getText (_cfg >> "function"),
        _timeout,
        _source
    ];
} forEach ("true" configClasses (configFile >> "CfgTBDTools"));

_out
