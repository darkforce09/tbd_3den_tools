#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_stashOverlayForPlay.sqf
    Author: Darkforce
    Description:
        Safeguard invoked on onMissionPreview and onMissionSave when
        GVAR(autoCleanOverlayOnPlay) is enabled: snapshots any active
        [TBD AI Overlay] markers, comments, and polylines into uiNamespace and
        strips them from the 3DEN scene so temporary planning overlays never
        bake into saved mission.sqm or exported .pbo scenarios.
    Parameter(s): None
    Returns: None
*/

private _autoClean = if (isNil QGVAR(autoCleanOverlayOnPlay)) then { true } else { GVAR(autoCleanOverlayOnPlay) };
if (!_autoClean || {!is3DEN}) exitWith {};

private _activeSpecs = +(uiNamespace getVariable [QGVAR(activeOverlaySpecs), []]);
private _trackedPolys = uiNamespace getVariable [QGVAR(overlayPolylines), []];

private _hasLayer = false;
{
    if (((_x get3DENAttribute "name") param [0, ""]) == "[TBD AI Overlay]") exitWith {
        _hasLayer = true;
    };
} forEach (all3DENEntities param [6, []]);

if (!_hasLayer && {count _trackedPolys == 0}) exitWith {};

// If user had manual entities inside [TBD AI Overlay] without recorded specs, capture markers before clearing.
if (_hasLayer && {count _activeSpecs == 0}) then {
    private _capturedMarkers = [];
    {
        if (((_x get3DENAttribute "name") param [0, ""]) == "[TBD AI Overlay]") then {
            {
                if (_x isEqualType "" && {_x != ""}) then {
                    private _mp = getMarkerPos _x;
                    private _ms = getMarkerSize _x;
                    _capturedMarkers pushBack (createHashMapFromArray [
                        ["x", _mp select 0],
                        ["y", _mp select 1],
                        ["shape", markerShape _x],
                        ["marker_type", markerType _x],
                        ["color", markerColor _x],
                        ["brush", markerBrush _x],
                        ["text", markerText _x],
                        ["a", _ms param [0, 1]],
                        ["b", _ms param [1, 1]],
                        ["angle_deg", markerDir _x],
                        ["alpha", markerAlpha _x]
                    ]);
                };
            } forEach (get3DENLayerEntities _x);
        };
    } forEach (all3DENEntities param [6, []]);

    if (_capturedMarkers isNotEqualTo []) then {
        _activeSpecs pushBack (createHashMapFromArray [
            ["clear_existing", false],
            ["markers", _capturedMarkers],
            ["polylines", []],
            ["comments", []],
            ["notification", ""]
        ]);
    };
};

uiNamespace setVariable [QGVAR(stashedOverlaySpecs), _activeSpecs];
[false] call FUNC(clearOverlay);
systemChat (localize LSTRING(Msg_OverlayStashed));
