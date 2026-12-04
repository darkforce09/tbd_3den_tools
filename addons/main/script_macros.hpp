#include "\x\cba\addons\main\script_macros_common.hpp"
#include "\x\cba\addons\xeh\script_xeh.hpp"

#define DFUNC(var1) TRIPLES(ADDON,fnc,var1)

// PREP_SUB(role,name) compiles functions\<role>\fnc_<name>.sqf into tbd_3den_tools_<component>_fnc_<name>.
#ifdef DISABLE_COMPILE_CACHE
    #undef PREP
    #define PREP(fncName) DFUNC(fncName) = compile preprocessFileLineNumbers QPATHTOF(functions\DOUBLES(fnc,fncName).sqf)
    #define PREP_SUB(role,fncName) DFUNC(fncName) = compile preprocessFileLineNumbers QPATHTOF(functions\role\DOUBLES(fnc,fncName).sqf)
    #define PREP_RECOMPILE_START if (isNil "TBD_PREP_RECOMPILE") then {TBD_RECOMPILES = []; TBD_PREP_RECOMPILE = {{call _x} forEach TBD_RECOMPILES}}; private _recomp = {
    #define PREP_RECOMPILE_END }; call _recomp; TBD_RECOMPILES pushBack _recomp;
#else
    #undef PREP
    #define PREP(fncName) [QPATHTOF(functions\DOUBLES(fnc,fncName).sqf), QFUNC(fncName)] call CBA_fnc_compileFunction
    #define PREP_SUB(role,fncName) [QPATHTOF(functions\role\DOUBLES(fnc,fncName).sqf), QFUNC(fncName)] call CBA_fnc_compileFunction
    #define PREP_RECOMPILE_START /* */
    #define PREP_RECOMPILE_END /* */
#endif

// The calling component's state HashMap, declared in its state\fnc_initState.sqf. Lives in
// uiNamespace so it survives 3DEN mission reloads and empty-scenario mission namespaces.
#define STATE (uiNamespace getVariable QGVAR(state))

// A memo cache (HashMap or Array) pre-created in the component's state. Read with CACHE and
// mutate in place, or replace wholesale with CACHE_SET; these are the only state writes queries may do.
#define CACHE(name) ((STATE get "caches") get name)
#define CACHE_SET(name,value) ((STATE get "caches") set [name, value])

// Rounds value to 1/factor without a function call (safe in hot loops). Arguments must not contain commas.
#define ROUND_TO(value,factor) ((round ((value) * (factor))) / (factor))

// Resolves a registered function name to code at call time. Falls back to uiNamespace because
// empty 3DEN scenarios can start without the precompiled functions in missionNamespace.
#define RESOLVE_FNC(name) (missionNamespace getVariable [name, uiNamespace getVariable [name, {}]])
