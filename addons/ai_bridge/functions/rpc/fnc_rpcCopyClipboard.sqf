#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_rpcCopyClipboard.sqf
    Author: Darkforce
    Description:
        copy_clipboard RPC: copies text (e.g. a compiled Sweet Markers briefing)
        to the system clipboard.
    Parameter(s):
        _params (HashMap): {text: String}
    Returns:
        HashMap: {copied: true}
*/

params [["_params", createHashMap, [createHashMap]]];

private _txt = _params getOrDefault ["text", ""];
copyToClipboard _txt;
createHashMapFromArray [["copied", true]]
