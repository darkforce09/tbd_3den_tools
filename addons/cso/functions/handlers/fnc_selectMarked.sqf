#include "\z\tbd_3den_tools\addons\cso\script_component.hpp"
/*
    File: fnc_selectMarked.sqf
    Author: Darkforce
    Description:
        Finds and selects all placed mission objects marked with "CSObject".
    Parameter(s): None
    Returns: None
*/

private _markedObjects = call FUNC(collectSimpleObjects);

if (count _markedObjects > 0) then {
    set3DENSelected _markedObjects;
    systemChat format [localize LSTRING(FoundSelected), count _markedObjects];
} else {
    systemChat (localize LSTRING(Warn_NoObjects));
    playSound "FD_CP_Not_Clear_F";
};
