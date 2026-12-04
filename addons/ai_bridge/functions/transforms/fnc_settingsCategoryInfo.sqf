#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_settingsCategoryInfo.sqf
    Author: Darkforce
    Description:
        Engine facts of a settings category: the options display class, the
        IDC of the engine button that opens it (main menu, Options hub, pause
        menu), and the 3DEN action that opens it from the editor.
    Parameter(s):
        _category (String): "video", "audio", "game", "controls", or "cba"
    Returns:
        Array: [displayClass, openerIdc, edenAction] ("", -1, "" for CBA)
*/

params [["_category", "", [""]]];

createHashMapFromArray [
    ["video", ["RscDisplayOptionsVideo", 301, "OptionsVideo"]],
    ["audio", ["RscDisplayOptionsAudio", 302, "OptionsAudio"]],
    ["game", ["RscDisplayGameOptions", 307, "OptionsGame"]],
    ["controls", ["RscDisplayConfigure", 303, "OptionsControls"]]
] getOrDefault [_category, ["", -1, ""]]
