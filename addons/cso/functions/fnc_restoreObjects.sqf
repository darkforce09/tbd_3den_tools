#include "\z\tbd_3den_tools\addons\cso\script_component.hpp"
/*
    File: fnc_restoreObjects.sqf
    Author: Darkforce
    Description:
        Restores serialized entity tuples into the active 3DEN mission inside
        a grouped undo/redo history transaction and organized 3DEN layer tree.
    Parameter(s):
        _soData    (Array):  Serialized entity tuples
        _layerName (String): Root 3DEN layer name for restored entities
    Returns: None
*/

params ["_soData", ["_layerName", "TBD_Restored_Group", [""]]];

if (isNil "_soData" || {!(_soData isEqualType [])}) exitWith {
    systemChat (localize LSTRING(Err_InvalidRestoration));
};

collect3DENHistory {
    private _rootLayerID = -1 add3DENLayer _layerName;
    private _scaleLayerMap = createHashMap;
    private _subLayerMap = createHashMap;
    private _textureCache = createHashMap;
    private _restoredCount = 0;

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

    {
        _x params [
            "_class",
            "_path",
            "_pos",
            "_dir",
            "_vec",
            "_tex",
            "_scale",
            "_align",
            "_super",
            "_local",
            "_rotAttr",
            "_mode",
            "_customProps"
        ];

        if (_pos isEqualType "") then { _pos = parseSimpleArray _pos; };
        if (isNil "_scale") then { _scale = 1; };
        if (isNil "_mode" || {!(_mode isEqualType "")}) then { _mode = "Object"; };
        if (isNil "_customProps") then { _customProps = []; };

        if (isNil "_class") then {
            _class = "";
        } else {
            if (!(_class isEqualType "")) then { _class = str _class; };
        };

        private _ent = objNull;
        if (_mode == "Marker") then {
            if (_class regexMatch "^[0-9]+$") then { _class = "mil_dot"; };
            _ent = create3DENEntity ["Marker", _class, [0, 0, 0]];
        } else {
            if (_mode == "Waypoint") then {
                _ent = create3DENEntity ["Waypoint", _class, [0, 0, 0]];
            } else {
                _ent = create3DENEntity [_mode, _class, [0, 0, 0]];
            };
        };

        private _failed = false;
        if (_mode == "Marker") then {
            if (!(_ent isEqualType "") || {_ent == ""}) then { _failed = true; };
        } else {
            if (_ent isEqualType objNull && {isNull _ent}) then { _failed = true; };
        };

        if (_failed) then {
            systemChat format [localize LSTRING(Warn_CreateClass), _class];
        } else {
            if (_mode in ["Marker", "Waypoint"]) then {
                _ent set3DENAttribute ["position", _pos];
            } else {
                _ent setPosWorld _pos;
                _ent set3DENAttribute ["position", getPosATL _ent];
            };

            if (!isNil "_rotAttr") then {
                _ent set3DENAttribute ["rotation", _rotAttr];
            } else {
                if (!(_mode in ["Marker", "Waypoint"])) then {
                    _ent setVectorDirAndUp _vec;
                };
            };

            private _scaleLayerID = -1;
            private _targetScale = if (!isNil "_scale") then { _scale } else { 1 };
            if (_targetScale in _scaleLayerMap) then {
                _scaleLayerID = _scaleLayerMap get _targetScale;
            } else {
                _scaleLayerID = _rootLayerID add3DENLayer format ["Scale: %1", _targetScale];
                _scaleLayerMap set [_targetScale, _scaleLayerID];
            };

            private _hasTexture = false;
            {
                if (_x != "") exitWith { _hasTexture = true; };
            } forEach _tex;
            private _subName = ["No_Texture", "Custom_Texture"] select _hasTexture;

            private _finalLayerID = _scaleLayerID;
            if (_mode in ["Object", "Logic"]) then {
                private _subKey = format ["%1_%2", _scaleLayerID, _subName];
                if (_subKey in _subLayerMap) then {
                    _finalLayerID = _subLayerMap get _subKey;
                } else {
                    _finalLayerID = _scaleLayerID add3DENLayer _subName;
                    _subLayerMap set [_subKey, _finalLayerID];
                };
            };

            _ent set3DENLayer _finalLayerID;

            {
                _x params ["_attr", "_val"];
                if (!isNil "_val") then {
                    switch (_attr) do {
                        case "size3": { _ent set3DENAttribute ["size3", _val]; };
                        case "activation": { _ent set3DENAttribute ["activationBy", _val]; };
                        case "type": {
                            if (_mode == "Trigger") then { _ent set3DENAttribute ["triggerType", _val]; };
                            if (_mode == "Marker") then { _ent set3DENAttribute ["markerType", _val]; };
                            if (_mode == "Waypoint") then { _ent set3DENAttribute ["waypointType", _val]; };
                        };
                        case "shape": { _ent set3DENAttribute ["markerShape", _val]; };
                        case "size": { _ent set3DENAttribute ["size2", _val]; };
                        case "text": { _ent set3DENAttribute ["text", _val]; };
                        case "expActiv": { _ent set3DENAttribute ["onActivation", _val]; };
                        case "expDeactiv": { _ent set3DENAttribute ["onDeactivation", _val]; };
                        case "condition": { _ent set3DENAttribute ["condition", _val]; };
                        case "timeout": { _ent set3DENAttribute ["timeout", _val]; };
                        case "color": { _ent set3DENAttribute ["baseColor", _val]; };
                        case "brush": { _ent set3DENAttribute ["brush", _val]; };
                        case "alpha": { _ent set3DENAttribute ["alpha", _val]; };
                        case "speed": { _ent set3DENAttribute ["speed", _val]; };
                        case "behavior": { _ent set3DENAttribute ["behaviour", _val]; };
                        case "combat": { _ent set3DENAttribute ["combatMode", _val]; };
                        case "form": { _ent set3DENAttribute ["formation", _val]; };
                    };
                };
            } forEach _customProps;

            if (_mode == "Object") then {
                if (!isNil "_scale") then {
                    _ent set3DENAttribute ["Scale", _scale];
                    _ent set3DENAttribute ["ENH_objectScaling", _scale];
                    _ent setObjectScale _scale;
                };

                {
                    if (_x != "") then {
                        private _cleanTex = "";
                        if (_x in _textureCache) then {
                            _cleanTex = _textureCache get _x;
                        } else {
                            _cleanTex = [_x] call _fnc_cleanPath;
                            _textureCache set [_x, _cleanTex];
                        };
                        _ent setObjectTexture [_forEachIndex, _cleanTex];
                    };
                } forEach _tex;

                _ent set3DENAttribute ["CSObject", true];
                if (!isNil "_align") then { _ent set3DENAttribute ["CSO_Align", _align]; };
                if (!isNil "_super") then { _ent set3DENAttribute ["CSO_Super", _super]; };
                if (!isNil "_local") then { _ent set3DENAttribute ["CSO_Local", _local]; };
            };

            _restoredCount = _restoredCount + 1;
        };
    } forEach _soData;

    systemChat format [localize LSTRING(Success_Restored), _restoredCount, _layerName];
};
