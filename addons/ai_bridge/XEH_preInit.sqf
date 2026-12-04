#include "script_component.hpp"

ADDON = false;

PREP_RECOMPILE_START;
#include "XEH_PREP.hpp"
PREP_RECOMPILE_END;

#include "initSettings.inc.sqf"

call FUNC(initState);
call FUNC(registerRpcMethods);
call FUNC(configureBridge);

if (is3DEN) then {
    call FUNC(init3DEN);
};

ADDON = true;
