#include "script_component.hpp"

#include "XEH_PREP.hpp"

call FUNC(initState);

// Start loopback listener on default port 19833 at main menu load; XEH_preInit
// applies any user-customized CBA Addon Options once settings initialize.
private _defaultCfg = createHashMapFromArray [
    ["enabled", true],
    ["port", 19833]
];
["ai_bridge.configure", _defaultCfg] call EFUNC(main,callExtension);

// Config-declared external mod tools are available from the main menu on.
call FUNC(resetExternalTools);
