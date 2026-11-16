#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_drawOverlay.sqf
    Author: Darkforce
    Description:
        Renders non-destructive tactical markers (ICON, RECTANGLE, ELLIPSE with
        icon-scale clamping), multi-point POLYLINE routes, and 3D comments into
        the dedicated [TBD AI Overlay] 3DEN layer inside a single Undo/Redo
        history transaction.
    Parameter(s):
        _params (HashMap): DrawOverlayRequest fields
    Returns:
        HashMap: {created_entity_ids: [...], created_polylines: [...]}
*/

params [["_params", createHashMap, [createHashMap]]];

private _clearExisting = _params getOrDefault ["clear_existing", false];
if (_clearExisting) then {
    [false] call FUNC(clearOverlay);
};

private _markers = _params getOrDefault ["markers", []];
private _polylines = _params getOrDefault ["polylines", []];
private _comments = _params getOrDefault ["comments", []];
private _notif = _params getOrDefault ["notification", ""];

private _createdIds = [];
private _createdPolys = [];

collect3DENHistory {
    // Locate or create the dedicated "[TBD AI Overlay]" 3DEN layer.
    private _layerId = -1;
    {
        if (((_x get3DENAttribute "name") param [0, ""]) == "[TBD AI Overlay]") exitWith {
            _layerId = _x;
        };
    } forEach (all3DENEntities param [6, []]);

    if (_layerId < 0) then {
        _layerId = -1 add3DENLayer "[TBD AI Overlay]";
    };

    // 1. Create 3DEN icon & area markers with strict icon-scale clamping.
    {
        private _mx = _x getOrDefault ["x", 0];
        private _my = _x getOrDefault ["y", 0];
        private _mShape = toUpperANSI (_x getOrDefault ["shape", "ICON"]);
        private _mType = _x getOrDefault ["marker_type", "mil_dot"];
        private _mColor = _x getOrDefault ["color", "ColorCIV"];
        private _mBrush = _x getOrDefault ["brush", "SolidBorder"];
        private _mText = _x getOrDefault ["text", ""];
        private _mA = _x getOrDefault ["a", 1.0];
        private _mB = _x getOrDefault ["b", 1.0];
        private _mAng = _x getOrDefault ["angle_deg", 0.0];
        private _mAlpha = (_x getOrDefault ["alpha", 0.85]) max 0.0 min 1.0;

        private _createClass = [_mType, "mil_dot"] select ((_mShape in ["RECTANGLE", "ELLIPSE"]) || {_mType == ""});

        private _mEnt = create3DENEntity ["Marker", _createClass, [_mx, _my, 0]];
        if (_mEnt isEqualType "" && {_mEnt != ""}) then {
            _mEnt set3DENLayer _layerId;
            _mEnt set3DENAttribute ["baseColor", _mColor];
            _mEnt set3DENAttribute ["alpha", _mAlpha];
            _mEnt set3DENAttribute ["rotation", _mAng];
            _mEnt set3DENAttribute ["text", _mText];

            if (_mShape in ["RECTANGLE", "ELLIPSE"]) then {
                private _shapeEnum = parseNumber (_mShape == "ELLIPSE");
                private _radA = _mA max 1.0;
                private _radB = _mB max 1.0;
                _mEnt set3DENAttribute ["markerType", _shapeEnum];
                _mEnt set3DENAttribute ["brush", _mBrush];
                _mEnt set3DENAttribute ["size2", [_radA, _radB]];

                _mEnt setMarkerShapeLocal _mShape;
                _mEnt setMarkerBrushLocal _mBrush;
                _mEnt setMarkerSizeLocal [_radA, _radB];
            } else {
                // Clamp icon marker dimensions to <= 2.5 so area radii never create giant map-wide icons.
                private _scA = _mA max 0.1 min 2.5;
                private _scB = _mB max 0.1 min 2.5;
                _mEnt set3DENAttribute ["markerType", -1];
                _mEnt set3DENAttribute ["itemClass", _createClass];
                _mEnt set3DENAttribute ["size2", [_scA, _scB]];

                _mEnt setMarkerShapeLocal "ICON";
                _mEnt setMarkerTypeLocal _createClass;
                _mEnt setMarkerSizeLocal [_scA, _scB];
            };

            _mEnt setMarkerColorLocal _mColor;
            _mEnt setMarkerAlphaLocal _mAlpha;
            _mEnt setMarkerDirLocal _mAng;
            _mEnt setMarkerTextLocal _mText;

            _createdIds pushBack (get3DENEntityID _mEnt);
        };
    } forEach _markers;

    // 2. Create floating 3D/2D comments inside [TBD AI Overlay].
    {
        private _cx = _x getOrDefault ["x", 0];
        private _cy = _x getOrDefault ["y", 0];
        private _czAgl = _x getOrDefault ["z_agl_m", 4.0];
        private _cText = _x getOrDefault ["text", ""];
        if (_cText != "") then {
            private _cEnt = create3DENEntity ["Comment", "Comment", [_cx, _cy, _czAgl]];
            if (!isNull _cEnt) then {
                _cEnt set3DENLayer _layerId;
                _cEnt set3DENAttribute ["name", _cText];
                _createdIds pushBack (get3DENEntityID _cEnt);
            };
        };
    } forEach _comments;
};

// 3. Create multi-point local POLYLINE markers (outside mission.sqm, tracked for clean removal/restoration).
private _trackedPolys = uiNamespace getVariable [QGVAR(overlayPolylines), []];
private _polyCounter = uiNamespace getVariable [QGVAR(overlayPolySeq), 0];

{
    private _pts = _x getOrDefault ["points", []];
    if (count _pts >= 2) then {
        _polyCounter = _polyCounter + 1;
        private _pName = format ["_tbd_ai_poly_%1", _polyCounter];
        private _p0 = _pts select 0;
        private _flat = [];
        {
            _flat pushBack (_x select 0);
            _flat pushBack (_x select 1);
        } forEach _pts;

        createMarkerLocal [_pName, [_p0 select 0, _p0 select 1, 0]];
        _pName setMarkerShapeLocal "POLYLINE";
        _pName setMarkerColorLocal (_x getOrDefault ["color", "ColorWEST"]);
        _pName setMarkerAlphaLocal ((_x getOrDefault ["alpha", 0.92]) max 0.0 min 1.0);
        _pName setMarkerPolylineLocal _flat;

        _trackedPolys pushBack _pName;
        _createdPolys pushBack _pName;
    };
} forEach _polylines;

uiNamespace setVariable [QGVAR(overlayPolySeq), _polyCounter];
uiNamespace setVariable [QGVAR(overlayPolylines), _trackedPolys];

// Record overlay batch in activeOverlaySpecs so preview/save stashing can restore exact polylines & markers.
private _specLog = uiNamespace getVariable [QGVAR(activeOverlaySpecs), []];
private _storedCopy = createHashMapFromArray [
    ["clear_existing", false],
    ["markers", _markers],
    ["polylines", _polylines],
    ["comments", _comments],
    ["notification", ""]
];
_specLog pushBack _storedCopy;
uiNamespace setVariable [QGVAR(activeOverlaySpecs), _specLog];

if (_notif != "" && {is3DEN}) then {
    ["3DENNotification", [_notif, 0]] call BIS_fnc_3DENNotification;
};

createHashMapFromArray [
    ["created_entity_ids", _createdIds],
    ["created_polylines", _createdPolys]
]
