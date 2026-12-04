#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_clearOverlay.sqf
    Author: Darkforce
    Description:
        Removes all entities inside the [TBD AI Overlay] 3DEN layer, deletes
        all AI Bridge POLYLINE markers, and optionally clears the active AI
        Focus Zone and interactive sightline/viewshed probes.
    Parameter(s):
        _clearProbesAndZone (Boolean): Also clear Focus Zone and LOS/Viewshed probes
    Returns:
        HashMap: {cleared: true}
*/

params [["_clearProbesAndZone", true, [false]]];

// 1. Delete all tracked and prefix-matched local POLYLINE markers.
private _trackedPolys = STATE getOrDefault ["overlayPolylines", []];
{
    deleteMarkerLocal _x;
} forEach _trackedPolys;

{
    if ((_x select [0, 13]) == "_tbd_ai_poly_") then {
        deleteMarkerLocal _x;
    };
} forEach allMapMarkers;

STATE set ["overlayPolylines", []];
STATE set ["activeOverlaySpecs", []];

// 2. Delete [TBD AI Overlay] 3DEN layer entities inside Undo/Redo history.
if (is3DEN) then {
    private _overlayLayers = [];
    {
        if (((_x get3DENAttribute "name") param [0, ""]) == "[TBD AI Overlay]") then {
            _overlayLayers pushBack _x;
        };
    } forEach (all3DENEntities param [6, []]);

    if (_overlayLayers isNotEqualTo []) then {
        collect3DENHistory {
            {
                private _ents = get3DENLayerEntities _x;
                if (_ents isNotEqualTo []) then {
                    delete3DENEntities _ents;
                };
                remove3DENLayer _x;
            } forEach _overlayLayers;
        };
    };
};

// 3. Optionally clear interactive Focus Zone and LOS/Viewshed probes.
if (_clearProbesAndZone) then {
    STATE deleteAt "focusZone";
    STATE deleteAt "focusPreview";
    STATE deleteAt "losProbe";
    STATE deleteAt "viewshedProbe";
    STATE deleteAt "viewshedRenderRays";
    call FUNC(pushContext);

    if (is3DEN) then {
        [localize LSTRING(Msg_Cleared), 0] call BIS_fnc_3DENNotification;
    };
};

createHashMapFromArray [["cleared", true]]
