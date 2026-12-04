#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_sessionControl.sqf
    Author: Darkforce
    Description:
        Saves the mission or starts a scenario preview, stashing the temporary
        AI overlay first so it never bakes into the mission.
    Parameter(s):
        _params (HashMap): {action: "save_mission" | "start_preview"}
    Returns:
        HashMap: {ok: true}
*/

params [["_params", createHashMap, [createHashMap]]];

private _act = _params getOrDefault ["action", ""];
if (_act == "save_mission") then {
    call FUNC(stashOverlayForPlay);
    do3DENAction "MissionSave";
};
if (_act == "start_preview") then {
    call FUNC(stashOverlayForPlay);
    do3DENAction "MissionPreview";
};
if (_act == "start_mp_preview") then {
    call FUNC(stashOverlayForPlay);
    do3DENAction "MissionPreviewMP";
};
if (_act == "end_mission") then {
    endMission "END1";
};
createHashMapFromArray [["ok", true]]
