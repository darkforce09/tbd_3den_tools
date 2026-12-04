#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_normalizeLobbySide.sqf
    Author: Darkforce
    Description:
        Normalizes a side alias or player icon path into a canonical lobby side
        key ("blufor", "opfor", "indfor", "civ", "virtual", or "unassigned").
    Parameter(s):
        _raw (String): Side string or lnbPicture path
    Returns:
        String: Canonical side identifier
*/

params [["_raw", "", [""]]];

private _low = toLower _raw;
if (_low in ["blufor", "west", "blue", "nato"] || {(_low find "playerwest") >= 0} || {(_low find "west") >= 0 && {(_low find "ca.paa") >= 0}}) exitWith { "blufor" };
if (_low in ["opfor", "east", "red", "csat"] || {(_low find "playereast") >= 0} || {(_low find "east") >= 0 && {(_low find "ca.paa") >= 0}}) exitWith { "opfor" };
if (_low in ["indfor", "ind", "guer", "guerrila", "independent", "green", "aaf"] || {(_low find "playerguer") >= 0} || {(_low find "guer") >= 0 && {(_low find "ca.paa") >= 0}}) exitWith { "indfor" };
if (_low in ["civ", "civilian", "civilians"] || {(_low find "playerciv") >= 0} || {(_low find "civ") >= 0 && {(_low find "ca.paa") >= 0}}) exitWith { "civ" };
if (_low in ["virtual", "logic", "spectator", "zeus", "curator"] || {(_low find "playervirtual") >= 0} || {(_low find "playerlogic") >= 0}) exitWith { "virtual" };
"unassigned"
