#include "\z\tbd_3den_tools\addons\ai_bridge\script_component.hpp"
/*
    File: fnc_resolveAttributeTargets.sqf
    Author: Darkforce
    Description:
        Resolves the 3DEN entities an entity-scope attribute request targets:
        the given entity IDs, or the current 3DEN selection of that type.
    Parameter(s):
        _scope (String): Entity type ("Object", "Group", "Trigger", "Waypoint", "Logic", "Marker", "Layer", "Comment")
        _ids (Array): 3DEN entity IDs ([] for the current selection)
    Returns:
        Array: 3DEN entities
*/

params [["_scope", "", [""]], ["_ids", [], [[]]]];

if (_ids isNotEqualTo []) exitWith {
    (_ids apply { get3DENEntity _x }) select { !(_x isEqualTo -1) && {!(_x isEqualTo objNull)} && {!(_x isEqualTo grpNull)} && {!(_x isEqualTo "")} }
};
get3DENSelected toLower _scope
