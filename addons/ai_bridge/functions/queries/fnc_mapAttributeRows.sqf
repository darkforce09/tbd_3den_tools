#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_mapAttributeRows.sqf
    Author: Darkforce
    Description:
        Maps the attribute rows of an open Display3DENEditAttributes to
        property keys. Rows are the controls groups whose parent is an
        "Attributes" group, in dialog order; each row class is its attribute
        control class. Rows are aligned with the scope's attribute configs in
        config order, skipping configs whose control differs (attributes
        hidden by their condition create no row).
    Parameter(s):
        _display (Display): Display3DENEditAttributes
        _scope (String): Mission section or entity type the dialog was opened for
        _propertyPrefix (String): Module class for module attributes, "" otherwise
    Returns:
        Array: [[property, rowControlsGroup], ...]
*/

disableSerialization;
params [["_display", displayNull, [displayNull]], ["_scope", "", [""]], ["_propertyPrefix", "", [""]]];

private _catRoot = if (isClass (configFile >> "Cfg3DEN" >> "Mission" >> _scope)) then {
    configFile >> "Cfg3DEN" >> "Mission" >> _scope >> "AttributeCategories"
} else {
    configFile >> "Cfg3DEN" >> _scope >> "AttributeCategories"
};
private _attrCfgs = [];
{
    { _attrCfgs pushBack [_x, ""]; } forEach ("true" configClasses (_x >> "Attributes"));
} forEach ("true" configClasses _catRoot);
if (_propertyPrefix != "") then {
    { _attrCfgs pushBack [_x, _propertyPrefix]; } forEach ("true" configClasses (configFile >> "CfgVehicles" >> _propertyPrefix >> "Attributes"));
};

private _rows = (allControls _display) select {
    ctrlType _x == 15 && {ctrlClassName (ctrlParentControlsGroup _x) == "Attributes"}
};

private _pairs = [];
private _cursor = 0;
{
    private _rowClass = ctrlClassName _x;
    private _row = _x;
    while {_cursor < count _attrCfgs} do {
        (_attrCfgs select _cursor) params ["_cfg", "_prefix"];
        _cursor = _cursor + 1;
        if (getText (_cfg >> "control") == _rowClass) exitWith {
            _pairs pushBack [([_cfg, _prefix] call FUNC(describeAttribute)) get "property", _row];
        };
    };
} forEach _rows;

_pairs
