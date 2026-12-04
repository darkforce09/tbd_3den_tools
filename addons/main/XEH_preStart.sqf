#include "script_component.hpp"

#include "XEH_PREP.hpp"

// Other components call the extension from their preStart, which needs the main state.
call FUNC(initState);
