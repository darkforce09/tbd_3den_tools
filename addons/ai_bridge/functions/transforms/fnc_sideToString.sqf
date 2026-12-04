#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_sideToString.sqf
    Author: Darkforce
    Description:
        Maps a side to the wire-protocol side tag.
    Parameter(s):
        _side (Side): Side value
    Returns:
        String: "WEST", "EAST", "GUER", "CIV", or "EMPTY"
*/

params [["_side", sideUnknown, [sideUnknown]]];

switch (_side) do {
    case west: { "WEST" };
    case east: { "EAST" };
    case independent: { "GUER" };
    case civilian: { "CIV" };
    default { "EMPTY" };
}
