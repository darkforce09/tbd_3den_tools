#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_collectServerBrowser.sqf
    Author: Darkforce
    Description:
        Reads the server browser (RscDisplayMultiplayer): tab buttons, session
        list rows, selected row, and detail lines of the selected server. The
        session and detail lists are engine-owned: only lbSize, lbText, and
        lbCurSel are safe on them (other list accessors crash the game).
    Parameter(s):
        _display (Display): Server browser display
    Returns:
        HashMap: ServerBrowserState
*/

disableSerialization;
params [["_display", displayNull, [displayNull]]];

private _tabs = [];
private _details = [];
{
    private _class = ctrlClassName _x;
    if (ctrlShown _x) then {
        if ((_class select [0, 3]) == "Tab" && {ctrlType _x in [1, 16]}) then {
            _tabs pushBack _class;
        };
        if ((_class find "ServerDetail") >= 0) then {
            if (ctrlType _x in [4, 5]) then {
                for "_i" from 0 to (((lbSize _x) min 64) - 1) do {
                    private _line = _x lbText _i;
                    if (_line != "") then { _details pushBack _line; };
                };
            } else {
                // Picture controls hold texture paths, not detail text.
                private _text = ctrlText _x;
                if (_text != "" && {(_text select [0, 2]) != "#("} && {(toLower _text find ".paa") < 0}) then { _details pushBack _text; };
            };
        };
    };
} forEach (allControls _display);

private _sessions = [_display, -1, "CA_ValueSessions"] call FUNC(findControl);
private _rows = [];
private _selected = -1;
if (!isNull _sessions) then {
    _selected = lbCurSel _sessions;
    for "_i" from 0 to ((lbSize _sessions) - 1) do {
        _rows pushBack createHashMapFromArray [["row_index", _i], ["text", _sessions lbText _i]];
    };
};

createHashMapFromArray [
    ["tabs", _tabs],
    ["rows", _rows],
    ["selected_row", _selected],
    ["details", _details]
]
