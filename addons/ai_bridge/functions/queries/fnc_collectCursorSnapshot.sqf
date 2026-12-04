#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_collectCursorSnapshot.sqf
    Author: Darkforce
    Description:
        Resolves the Ask AI cursor point: the right-click position when the
        context menu opened within the last 4 seconds, else the mouse position on
        the 2D map or in 3D. Adds terrain slope/surface and, optionally, the
        hovered 3DEN entity (right-click target or mouse-over object).
    Parameter(s):
        _includeHover (Boolean): Also resolve the hovered entity
    Returns:
        HashMap: {pos_xy_asl, slope_deg, surface_type, map_open, hovered_entity (optional)}
*/

params [["_includeHover", true, [false]]];

private _cursorAsl = [0, 0, 0];
private _mapOpen = false;
private _hoverInfo = nil;

private _rcSnap = STATE get "lastRightClick";
if (!isNil "_rcSnap" && {_rcSnap isEqualType []} && {count _rcSnap >= 4} && {(diag_tickTime - (_rcSnap select 3)) <= 4.0}) then {
    _rcSnap params ["_menuData", "_clickAsl", "_wasMapOpen"];
    _cursorAsl = _clickAsl;
    _mapOpen = _wasMapOpen;

    private _hovEnt = [objNull, _menuData param [1, objNull]] select _includeHover;
    if (_hovEnt isEqualType objNull && {!isNull _hovEnt}) then {
        private _hp = getPosASL _hovEnt;
        _hoverInfo = createHashMapFromArray [
            ["entity_type", ["object", "trigger"] select (_hovEnt isKindOf "EmptyDetector")],
            ["id", get3DENEntityID _hovEnt],
            ["class_name", typeOf _hovEnt],
            ["name", (_hovEnt get3DENAttribute "Name") param [0, ""]],
            ["pos_xy_asl", (_hp apply { ROUND_TO(_x,100) })],
            ["dir_deg", ROUND_TO(getDir _hovEnt,10)]
        ];
    } else {
        if (_hovEnt isEqualType grpNull && {!isNull _hovEnt}) then {
            private _ldr = leader _hovEnt;
            private _lp = if (!isNull _ldr) then { getPosASL _ldr } else { _cursorAsl };
            _hoverInfo = createHashMapFromArray [
                ["entity_type", "group"],
                ["id", get3DENEntityID _hovEnt],
                ["name", groupId _hovEnt],
                ["pos_xy_asl", (_lp apply { ROUND_TO(_x,100) })],
                ["unit_count", count (units _hovEnt)]
            ];
        } else {
            if (_hovEnt isEqualType "" && {_hovEnt != ""}) then {
                private _mp = getMarkerPos _hovEnt;
                _hoverInfo = createHashMapFromArray [
                    ["entity_type", "marker"],
                    ["id", get3DENEntityID _hovEnt],
                    ["class_name", markerType _hovEnt],
                    ["name", markerText _hovEnt],
                    ["pos_xy_asl", [_mp select 0, _mp select 1, getTerrainHeightASL [_mp select 0, _mp select 1]]]
                ];
            };
        };
    };
} else {
    disableSerialization;
    private _disp = findDisplay 313;
    private _mapCtrl = if (!isNull _disp) then { _disp displayCtrl 51 } else { controlNull };
    _mapOpen = !isNull _mapCtrl && {ctrlShown _mapCtrl};
    if (_mapOpen) then {
        private _w2 = _mapCtrl ctrlMapScreenToWorld getMousePosition;
        private _wx = _w2 param [0, 0];
        private _wy = _w2 param [1, 0];
        _cursorAsl = [_wx, _wy, getTerrainHeightASL [_wx, _wy]];
    } else {
        _cursorAsl = AGLToASL (screenToWorld getMousePosition);
    };

    private _mOver = [[], get3DENMouseOver] select _includeHover;
    if (count _mOver >= 2) then {
        _mOver params ["_moType", "_moEnt"];
        if (_moType == "Object" && {_moEnt isEqualType objNull} && {!isNull _moEnt}) then {
            private _hp = getPosASL _moEnt;
            _hoverInfo = createHashMapFromArray [
                ["entity_type", "object"],
                ["id", get3DENEntityID _moEnt],
                ["class_name", typeOf _moEnt],
                ["name", (_moEnt get3DENAttribute "Name") param [0, ""]],
                ["pos_xy_asl", (_hp apply { ROUND_TO(_x,100) })],
                ["dir_deg", ROUND_TO(getDir _moEnt,10)]
            ];
        };
    };
};

private _cx = _cursorAsl select 0;
private _cy = _cursorAsl select 1;
private _nrm = surfaceNormal [_cx, _cy];
private _slopeDeg = (round ((acos ((_nrm param [2, 1]) max -1 min 1)) * 10)) / 10;

private _snapBundle = createHashMapFromArray [
    ["pos_xy_asl", _cursorAsl apply { ROUND_TO(_x,100) }],
    ["slope_deg", _slopeDeg],
    ["surface_type", surfaceType [_cx, _cy]],
    ["map_open", _mapOpen]
];
if (!isNil "_hoverInfo") then {
    _snapBundle set ["hovered_entity", _hoverInfo];
};

_snapBundle
