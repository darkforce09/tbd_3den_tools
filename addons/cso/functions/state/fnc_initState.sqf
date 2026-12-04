#include "\z\tbd_3den_tools\addons\cso\script_component.hpp"
/*
    File: fnc_initState.sqf
    Author: Darkforce
    Description:
        Declares the complete cso state schema in uiNamespace. Idempotent: merges
        missing defaults into an existing map.
    State keys:
        pendingDeleteObjects (Array): Marked objects awaiting the delete confirmation dialog
    Parameter(s): None
    Returns: None
*/

private _state = uiNamespace getVariable [QGVAR(state), createHashMap];
_state merge [createHashMapFromArray [
    ["pendingDeleteObjects", []]
], false];
uiNamespace setVariable [QGVAR(state), _state];
