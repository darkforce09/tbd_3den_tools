#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_syncExternalTools.sqf
    Author: Darkforce
    Description:
        Sends the complete external tool registry to Rust
        (ai_bridge.set_external_tools), which republishes it to MCP, OpenAI and
        OpenAPI clients and logs any tool it rejects.
    Parameter(s): None
    Returns: None
*/

private _tools = [];
{
    _y params ["_description", "_schema", "", "_timeout", "_source"];
    _tools pushBack createHashMapFromArray [
        ["name", _x],
        ["description", _description],
        ["input_schema", _schema],
        ["timeout_s", _timeout],
        ["source", _source]
    ];
} forEach (STATE get "externalTools");

(["ai_bridge.set_external_tools", createHashMapFromArray [["tools", _tools]]] call EFUNC(main,callExtension)) params ["_ok", "_res"];
if (_ok && {_res isEqualType createHashMap}) then {
    {
        diag_log text format ["[TBD 3den Tools] External tool rejected by the bridge: %1", _x];
    } forEach (_res getOrDefault ["rejected", []]);
};
