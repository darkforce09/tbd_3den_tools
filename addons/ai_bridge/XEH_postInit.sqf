#include "script_component.hpp"
/*
    File: XEH_postInit.sqf
    Author: Darkforce
    Description:
        Initializes AI Bridge callbacks and 3DEN hooks when entering the Eden
        Editor or a 3DEN mission preview.
    Parameter(s): None
    Returns: None
*/

call FUNC(initBridge);

if (is3DEN) then {
    call FUNC(init3DEN);
};
