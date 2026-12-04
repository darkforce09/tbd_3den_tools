#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_settingsCategories.sqf
    Author: Darkforce
    Description:
        RPC settings_categories: reports every settings category with its
        display class and whether it can be read on the current screen.
    Parameter(s):
        _params (HashMap): SettingsListCategoriesRequest DTO (unused)
    Returns:
        HashMap: SettingsListCategoriesResponse
*/

params [["_params", createHashMap, [createHashMap]]];

private _categories = ["video", "audio", "game", "controls", "cba"] apply {
    private _category = _x;
    private _class = ([_category] call FUNC(settingsCategoryInfo)) select 0;
    private _reason = switch (_category) do {
        case "controls": { "" };
        case "cba": {
            ["", "CBA settings initialize with a mission or the 3DEN editor"] select ((missionNamespace getVariable ["cba_settings_allSettings", []]) isEqualTo [])
        };
        default {
            ["", "open the main menu, the pause menu, or the 3DEN editor first"] select ((([_category] call FUNC(findSettingsOpener)) select 0) == "")
        };
    };
    createHashMapFromArray [
        ["category", _category],
        ["display_class", [_class, ""] select (_category == "controls")],
        ["available", _reason == ""],
        ["reason", _reason]
    ]
};

createHashMapFromArray [["categories", _categories]]
