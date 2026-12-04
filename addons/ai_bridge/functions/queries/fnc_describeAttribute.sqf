#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_describeAttribute.sqf
    Author: Darkforce
    Description:
        Describes one attribute config (Cfg3DEN or module Attributes) as an
        AttributeEntry without its value: property, labels, control class,
        editing family, options, and slider range. Options mirror the vanilla
        Combo/Toolbox loaders: the attribute's Values class, the control's
        itemsConfig path, toolbox strings[]/values[] (default save only), or
        the engine's Enabled/Disabled default of the plain Combo control.
        Options filled by control scripts stay empty; the live dialog
        (attributes_dialog inspect) shows them.
    Parameter(s):
        _cfg (Config): Attribute config class
        _propertyPrefix (String): Prefix for attributes without "property" (module class name), "" for none
    Returns:
        HashMap: AttributeEntry without "value"
*/

params [["_cfg", configNull, [configNull]], ["_propertyPrefix", "", [""]]];

private _control = getText (_cfg >> "control");
private _ctrlCfg = configFile >> "Cfg3DEN" >> "Attributes" >> _control;
private _chain = [];
private _cursor = _ctrlCfg;
while {isClass _cursor} do {
    _chain pushBack configName _cursor;
    _cursor = inheritsFrom _cursor;
};
private _kind = [_chain] call FUNC(classifyAttributeControl);
private _valueCfg = _ctrlCfg >> "Controls" >> "Value";

private _options = [];
private _option = { params ["_value", "_label"]; _options pushBack createHashMapFromArray [["value", _value], ["label", _label]]; };
if (isClass (_cfg >> "Values")) then {
    {
        private _value = if (isNumber (_x >> "value")) then { getNumber (_x >> "value") } else { getText (_x >> "value") };
        [_value, getText (_x >> "name")] call _option;
    } forEach ("true" configClasses (_cfg >> "Values"));
};
private _itemsCfg = _valueCfg >> "itemsConfig";
if (_options isEqualTo [] && {isClass _itemsCfg}) then {
    private _path = configFile;
    { _path = _path >> _x; } forEach getArray (_itemsCfg >> "path");
    private _textKey = getText (_itemsCfg >> "propertyText");
    {
        private _text = getText (_x >> _textKey);
        if (_text != "") then { [configName _x, _text] call _option; };
    } forEach ("true" configClasses _path);
};
// Toolbox rows map to stored values only when the control keeps the default save; custom
// attributeSave scripts (Rank, UnitPos, ...) translate the row index themselves.
private _strings = getArray (_valueCfg >> "strings");
if (_options isEqualTo [] && {_strings isNotEqualTo []} && {getText (_ctrlCfg >> "attributeSave") == ""}) then {
    private _values = getArray (_valueCfg >> "values");
    private _tooltips = getArray (_valueCfg >> "tooltips");
    {
        private _label = [_x, _tooltips param [_forEachIndex, _x]] select ((toLower _x find ".paa") >= 0);
        [_values param [_forEachIndex, _forEachIndex], _label] call _option;
    } forEach _strings;
};
if (_options isEqualTo [] && {_control == "Combo"}) then {
    [1, localize "str_enabled"] call _option;
    [0, localize "str_disabled"] call _option;
};

private _property = getText (_cfg >> "property");
if (_property == "") then {
    _property = [configName _cfg, format ["%1_%2", _propertyPrefix, configName _cfg]] select (_propertyPrefix != "");
};

private _entry = createHashMapFromArray [
    ["class_name", configName _cfg],
    ["property", _property],
    ["display_name", getText (_cfg >> "displayName")],
    ["tooltip", getText (_cfg >> "tooltip")],
    ["control", _control],
    ["kind", _kind],
    ["options", _options]
];
private _range = getArray (_valueCfg >> "sliderRange");
if (_kind == "slider" && {count _range == 2}) then {
    _entry set ["min", _range select 0];
    _entry set ["max", _range select 1];
};
_entry
