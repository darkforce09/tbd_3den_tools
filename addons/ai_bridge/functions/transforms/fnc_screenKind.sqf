#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_screenKind.sqf
    Author: Darkforce
    Description:
        Classifies an engine display into the screen kind reported by
        menu.get_state, by display class with an IDD fallback for displays
        whose class is unknown.
    Parameter(s):
        _class (String): Display config class ("" when unknown)
        _idd (Number): Display IDD
    Returns:
        String: Screen kind
*/

params [["_class", "", [""]], ["_idd", -1, [0]]];

private _byClass = createHashMapFromArray [
    ["RscDisplayMain", "main_menu"],
    ["RscDisplayMultiplayer", "server_browser"],
    ["RscDisplayInterrupt", "pause"],
    ["RscDisplayMPInterrupt", "pause"],
    ["RscDisplayOptions", "options"],
    ["RscDisplayOptionsVideo", "options"],
    ["RscDisplayOptionsAudio", "options"],
    ["RscDisplayGameOptions", "options"],
    ["RscDisplayConfigure", "options"],
    ["RscDisplayIPAddress", "direct_connect"],
    ["RscDisplayPassword", "password"],
    ["RscDisplayHostSettings", "lobby"],
    ["RscDisplayMultiplayerSetup", "lobby"],
    ["Display3DEN", "eden_editor"],
    ["RscDisplayMission", "mission"]
];
private _byIdd = createHashMapFromArray [
    [0, "main_menu"], [8, "server_browser"], [49, "pause"], [19, "direct_connect"],
    [64, "password"], [70, "lobby"], [132, "lobby"], [313, "eden_editor"], [46, "mission"]
];

_byClass getOrDefault [_class, _byIdd getOrDefault [_idd, "other"]]
