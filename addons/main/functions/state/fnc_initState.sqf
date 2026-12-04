#include "\z\tbd_3den_tools\addons\main\script_component.hpp"
/*
    File: fnc_initState.sqf
    Author: Darkforce
    Description:
        Declares the complete main state schema in uiNamespace. Idempotent: merges
        missing defaults into an existing map so re-runs (preStart, preInit, every
        3DEN init) keep live registrations and pick up new keys after a recompile.
    State keys:
        eventHandlers    (HashMap): Event name -> HashMap of subscriber key -> function name
        systems          (Array):   [[name, function name, interval s, last run tick], ...] in run order
        renderers        (Array):   [[name, function name], ...] called with [_mapCtrl, _is3D] in draw order
        lastSystemsFrame (Number):  diag_frameNo of the last systems run (once-per-frame guard)
        boundDisplay     (Display): Display3DEN instance whose 2D map Draw hook is attached
        extensionWarned  (Boolean): Missing-extension message already shown this session
    Parameter(s): None
    Returns: None
*/

private _state = uiNamespace getVariable [QGVAR(state), createHashMap];
_state merge [createHashMapFromArray [
    ["eventHandlers", createHashMap],
    ["systems", []],
    ["renderers", []],
    ["lastSystemsFrame", -1],
    ["boundDisplay", displayNull],
    ["extensionWarned", false]
], false];
uiNamespace setVariable [QGVAR(state), _state];
