#include "\z\tbd_3den_tools\addons\cso\script_component.hpp"
/*
    File: fnc_cleanTexturePath.sqf
    Author: Darkforce
    Description:
        Reduces an absolute (drive-letter) texture path to its file name so the
        serialized texture stays portable; relative game paths pass through.
    Parameter(s):
        _rawPath (String): Texture path as reported by getObjectTextures
    Returns:
        String: Portable texture path
*/

params [["_rawPath", "", [""]]];

if (_rawPath == "") exitWith { "" };
if (":" in _rawPath) then {
    (_rawPath splitString "/\") select -1
} else {
    _rawPath
};
