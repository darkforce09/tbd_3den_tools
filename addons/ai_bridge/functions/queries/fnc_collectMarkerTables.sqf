#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_collectMarkerTables.sqf
    Author: Darkforce
    Description:
        Lists the loaded CfgMarkerColors and usable CfgMarkers class names for
        the Sweet Markers compiler; cached for the session.
    Parameter(s): None
    Returns:
        HashMap: {colors: [String...], markers: [String...]}
*/

private _cached = CACHE("markerTables");
if (count _cached > 0) exitWith { _cached };

private _colors = ("true" configClasses (configFile >> "CfgMarkerColors")) apply { configName _x };
private _markers = (
    "getNumber (_x >> 'scope') > 0 && {!(getText (_x >> 'markerClass') in ['NATO_Sizes', 'Locations', 'Flags'])}"
    configClasses (configFile >> "CfgMarkers")
) apply { configName _x };

private _tbl = createHashMapFromArray [
    ["colors", _colors],
    ["markers", _markers]
];
CACHE_SET("markerTables",_tbl);
_tbl
