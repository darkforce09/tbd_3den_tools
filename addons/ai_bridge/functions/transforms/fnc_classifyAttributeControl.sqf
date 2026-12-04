#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_classifyAttributeControl.sqf
    Author: Darkforce
    Description:
        Derives the editing family of a 3DEN attribute from the inheritance
        chain of its Cfg3DEN >> Attributes control class.
    Parameter(s):
        _chain (Array): Control class names from the attribute control up to its root
    Returns:
        String: "checkbox", "expression", "list", "slider", "edit", or "custom"
*/

params [["_chain", [], [[]]]];

private _has = {
    params ["_prefix"];
    private _len = count _prefix;
    (_chain findIf {(_x select [0, _len]) == _prefix}) >= 0
};

switch (true) do {
    case (["Checkbox"] call _has): {"checkbox"};
    case (["EditCode"] call _has): {"expression"};
    case ((["Combo"] call _has) || {["Toolbox"] call _has}): {"list"};
    case (["Slider"] call _has): {"slider"};
    case (["Edit"] call _has): {"edit"};
    default {"custom"};
}
