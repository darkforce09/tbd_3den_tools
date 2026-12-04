#include "\z\tbd_3den_tools\addons\main\script_component.hpp"
/*
    File: fnc_replaceString.sqf
    Author: Darkforce
    Description:
        Replaces all occurrences of single-character delimiters in _find with _replacement.
    Parameter(s):
        _text        (String): Input string
        _find        (String): Delimiter characters to split on
        _replacement (String): Replacement string joined between parts
    Returns:
        String: Transformed string
*/

params [
    ["_text", "", [""]],
    ["_find", "", [""]],
    ["_replacement", "", [""]]
];

(_text splitString _find) joinString _replacement
