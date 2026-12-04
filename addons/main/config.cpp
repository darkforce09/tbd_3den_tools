#include "script_component.hpp"

class CfgPatches {
    class ADDON {
        name = QUOTE(ADDON);
        units[] = {};
        weapons[] = {};
        requiredVersion = REQUIRED_VERSION;
        requiredAddons[] = {"A3_Ui_F", "3den", "cba_main"};
        author = "Darkforce";
        authors[] = {"Darkforce"};
        VERSION_CONFIG;
    };

    // Saved missions list "TBD_3den_Tools" in addons[]; keep this class registered
    // so existing mission.sqm files load without missing-addon warnings.
    class TBD_3den_Tools {
        units[] = {};
        weapons[] = {};
        requiredVersion = REQUIRED_VERSION;
        requiredAddons[] = {};
        author = "Darkforce";
        authors[] = {"Darkforce"};
        VERSION_CONFIG;
    };
};

class CfgSettings {
    class CBA {
        class Versioning {
            class ADDON {
                class dependencies {
                    CBA[] = {"cba_main", REQUIRED_CBA_VERSION, "(true)"};
                };
            };
        };
    };
};

#include "CfgEventHandlers.hpp"

class ctrlMenuStrip;
class Display3DEN {
    class Controls {
        class MenuStrip: ctrlMenuStrip {
            class Items {
                items[] += {"TBD_Tools_Menu"};
                class TBD_Tools_Menu {
                    text = CSTRING(Menu_Title);
                    items[] = {};
                };
                class TBD_Menu_Separator {
                    value = 0;
                };
            };
        };
    };
};

class Cfg3DEN {
    class EventHandlers {
        class ADDON {
            init = QUOTE(call (uiNamespace getVariable 'FUNC(init3DEN)'));
            onTerrainNew = QUOTE(call (uiNamespace getVariable 'FUNC(init3DEN)'));
            onMissionNew = QUOTE(call (uiNamespace getVariable 'FUNC(init3DEN)'));
            onMissionLoad = QUOTE(call (uiNamespace getVariable 'FUNC(init3DEN)'));
            onMissionPreviewEnd = QUOTE(call (uiNamespace getVariable 'FUNC(init3DEN)'));
        };
    };
};

#define TBD_DEFINE_RSC_CLASSES
#include "ui_defines.hpp"
