#include "\z\tbd_3den_tools\addons\cso\script_component.hpp"
/*
    File: fnc_deleteMarkedObjects.sqf
    Author: Darkforce
    Description:
        Deletes the provided 3DEN objects inside a single undo/redo history block.
    Parameter(s):
        _objects (Array): 3DEN entities to delete
    Returns: None
*/

params [["_objects", [], [[]]]];

collect3DENHistory {
    delete3DENEntities _objects;
};

systemChat format [localize LSTRING(Success_Deleted), count _objects];
