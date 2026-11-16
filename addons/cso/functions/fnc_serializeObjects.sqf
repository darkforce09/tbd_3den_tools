#include "\z\tbd_3den_tools\addons\cso\script_component.hpp"
/*
    File: fnc_serializeObjects.sqf
    Author: Darkforce
    Description:
        Serializes 3DEN entities (Objects, Logic, Triggers, Markers, Waypoints)
        into portable arrays for library storage, Game Logic compaction, or
        clipboard export.
    Parameter(s):
        _objects (Array): 3DEN entities to serialize
    Returns:
        Array: Serialized entity tuples
*/

params [["_objects", [], [[]]]];

private _fnc_cleanPath = {
    params ["_rawPath"];
    if (_rawPath == "") exitWith { "" };
    if (":" in _rawPath) then {
        private _parts = _rawPath splitString "/\";
        _parts select -1
    } else {
        _rawPath
    };
};

private _fnc_posToString = {
    params ["_posVec"];
    format ["[%1,%2,%3]", (_posVec select 0) toFixed 4, (_posVec select 1) toFixed 4, (_posVec select 2) toFixed 4]
};

private _dataLines = [];
private _textureCache = createHashMap;

{
    private _obj = _x;
    private _mode = "Object";
    private _isObject = false;

    if (_obj isEqualType objNull) then {
        _isObject = true;
        if (_obj isKindOf "Logic") then { _mode = "Logic"; };
        if (_obj isKindOf "EmptyDetector") then { _mode = "Trigger"; };
    } else {
        if (_obj isEqualTypeAny ["", 0]) then { _mode = "Marker"; };
        if (_obj isEqualType []) then { _mode = "Waypoint"; };
    };

    private _pos = "[0,0,0]";
    private _dir = 0;
    private _vec = [[0, 1, 0], [0, 0, 1]];
    private _model = "";

    if (_isObject) then {
        _pos = [getPosWorld _obj] call _fnc_posToString;
        _dir = getDir _obj;
        _vec = [vectorDir _obj, vectorUp _obj];
        if (_mode == "Object") then {
            private _modelInfo = getModelInfo _obj;
            if (count _modelInfo > 1) then {
                _model = _modelInfo select 1;
                if (_model != "" && {!((_model select [0, 1]) in ["\", "/"])}) then {
                    _model = "\" + _model;
                };
            };
        };
    } else {
        private _rawPos = (_obj get3DENAttribute "position") select 0;
        if (!isNil "_rawPos") then {
            _pos = [_rawPos] call _fnc_posToString;
        };
    };

    private _tex = [];
    if (_mode == "Object") then {
        _tex = (getObjectTextures _obj) apply {
            private _orig = _x;
            if (_orig == "") then {
                ""
            } else {
                if (_orig in _textureCache) then {
                    _textureCache get _orig
                } else {
                    private _clean = [_orig] call _fnc_cleanPath;
                    _textureCache set [_orig, _clean];
                    _clean
                };
            };
        };
    };

    private _align = false;
    private _super = false;
    private _local = true;
    private _scaleAttr = 1;
    private _rotAttr = (_obj get3DENAttribute "rotation") select 0;

    if (_mode == "Object") then {
        _align = (_obj get3DENAttribute "CSO_Align") select 0;
        if (isNil "_align") then { _align = false; };
        _super = (_obj get3DENAttribute "CSO_Super") select 0;
        if (isNil "_super") then { _super = false; };
        _local = (_obj get3DENAttribute "CSO_Local") select 0;
        if (isNil "_local") then { _local = true; };
        _scaleAttr = (_obj get3DENAttribute "Scale") select 0;
        if (isNil "_scaleAttr") then { _scaleAttr = (_obj get3DENAttribute "ENH_objectScaling") select 0; };
        if (isNil "_scaleAttr") then { _scaleAttr = getObjectScale _obj; };
    };

    private _customProps = [];

    if (_mode == "Trigger") then {
        _customProps = [
            ["size3", (_obj get3DENAttribute "size3") select 0],
            ["activation", (_obj get3DENAttribute "activationBy") select 0],
            ["type", (_obj get3DENAttribute "triggerType") select 0],
            ["text", (_obj get3DENAttribute "text") select 0],
            ["expActiv", (_obj get3DENAttribute "onActivation") select 0],
            ["expDeactiv", (_obj get3DENAttribute "onDeactivation") select 0],
            ["condition", (_obj get3DENAttribute "condition") select 0],
            ["timeout", (_obj get3DENAttribute "timeout") select 0]
        ];
    };

    if (_mode == "Marker") then {
        _customProps = [
            ["text", (_obj get3DENAttribute "text") select 0],
            ["color", (_obj get3DENAttribute "baseColor") select 0],
            ["type", (_obj get3DENAttribute "markerType") select 0],
            ["shape", (_obj get3DENAttribute "markerShape") select 0],
            ["size", (_obj get3DENAttribute "size2") select 0],
            ["brush", (_obj get3DENAttribute "brush") select 0],
            ["alpha", (_obj get3DENAttribute "alpha") select 0]
        ];
    };

    if (_mode == "Waypoint") then {
        _customProps = [
            ["type", (_obj get3DENAttribute "waypointType") select 0],
            ["speed", (_obj get3DENAttribute "speed") select 0],
            ["behavior", (_obj get3DENAttribute "behaviour") select 0],
            ["combat", (_obj get3DENAttribute "combatMode") select 0],
            ["form", (_obj get3DENAttribute "formation") select 0]
        ];
    };

    private _class = "";
    if (_isObject) then {
        _class = typeOf _obj;
    } else {
        if (_mode == "Marker") then {
            if (_obj isEqualType "") then {
                private _missionType = getMarkerType _obj;
                if (_missionType != "") then { _class = _missionType; };
            };

            if (_class == "") then {
                private _shapeAttr = (_obj get3DENAttribute "markerShape") select 0;
                if (!isNil "_shapeAttr" && {_shapeAttr in ["RECTANGLE", "ELLIPSE"]}) then {
                    _class = _shapeAttr;
                } else {
                    private _typeAttr = (_obj get3DENAttribute "markerType") select 0;
                    if (!isNil "_typeAttr" && {_typeAttr isEqualType ""} && {_typeAttr != ""}) then {
                        _class = _typeAttr;
                    };
                };
            };

            if (_class == "") then {
                private _refID = str _obj;
                private _allMarkers = all3DENEntities select 5;
                private _matchedMarker = "";
                {
                    private _mName = (_x get3DENAttribute "name") select 0;
                    if ((!isNil "_mName" && {_mName isEqualTo _obj}) || {str _x == _refID}) exitWith {
                        _matchedMarker = _x;
                    };
                } forEach _allMarkers;

                if (_matchedMarker isNotEqualTo "") then {
                    private _sType = (_matchedMarker get3DENAttribute "markerType") select 0;
                    if (!isNil "_sType" && {_sType isEqualType ""} && {_sType != ""}) then {
                        _class = _sType;
                    } else {
                        private _sShape = (_matchedMarker get3DENAttribute "markerShape") select 0;
                        if (!isNil "_sShape" && {_sShape in ["RECTANGLE", "ELLIPSE"]}) then {
                            _class = _sShape;
                        };
                    };
                };
            };

            if (isNil "_class" || {!(_class isEqualType "")} || {_class regexMatch "^[0-9]+$"} || {_class == ""}) then {
                _class = "mil_dot";
            };
        };

        if (_mode == "Waypoint") then {
            _class = "Move";
            private _wt = (_obj get3DENAttribute "waypointType") select 0;
            if (!isNil "_wt" && {_wt isEqualType ""} && {_wt != ""}) then {
                _class = _wt;
            };
        };
    };

    _dataLines pushBack [_class, _model, _pos, _dir, _vec, _tex, _scaleAttr, _align, _super, _local, _rotAttr, _mode, _customProps];
} forEach _objects;

_dataLines
