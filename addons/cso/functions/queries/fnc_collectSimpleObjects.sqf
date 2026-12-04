#include "\z\tbd_3den_tools\addons\cso\script_component.hpp"
/*
    File: fnc_collectSimpleObjects.sqf
    Author: Darkforce
    Description:
        Scans all placed objects in the active Eden Editor mission and returns
        those with the "CSObject" attribute enabled.
    Parameter(s): None
    Returns:
        Array: Placed 3DEN object entities marked for CSO conversion
*/

private _allMissionObjects = all3DENEntities select 0;
private _markedObjects = [];

{
    private _isMarked = (_x get3DENAttribute "CSObject") select 0;
    if (!isNil "_isMarked" && {_isMarked}) then {
        _markedObjects pushBack _x;
    };
} forEach _allMissionObjects;

_markedObjects
