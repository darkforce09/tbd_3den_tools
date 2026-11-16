#include "script_component.hpp"

class CfgPatches {
    class ADDON {
        name = QUOTE(ADDON);
        units[] = {};
        weapons[] = {};
        requiredVersion = REQUIRED_VERSION;
        requiredAddons[] = {"tbd_3den_tools_main", "tbd_3den_tools_cso"};
        author = "Darkforce";
        authors[] = {"Darkforce"};
        VERSION_CONFIG;
    };
};

#include "CfgEventHandlers.hpp"

class Cfg3DEN {
    class ContextMenu {
        class Items {
            class TBD_Library_Context_Save_Object {
                action = QUOTE(call FUNC(openDialog));
                text = CSTRING(Context_Save);
                conditionShow = "selectedObject";
                value = 0;
            };
            class TBD_Library_Context_Save_Logic {
                action = QUOTE(call FUNC(openDialog));
                text = CSTRING(Context_Save);
                conditionShow = "selectedLogic";
                value = 0;
            };
            class TBD_Library_Context_Save_Trigger {
                action = QUOTE(call FUNC(openDialog));
                text = CSTRING(Context_Save);
                conditionShow = "selectedTrigger";
                value = 0;
            };
            class TBD_Library_Context_Save_Marker {
                action = QUOTE(call FUNC(openDialog));
                text = CSTRING(Context_Save);
                conditionShow = "selectedMarker";
                value = 0;
            };
            class TBD_Library_Context_Save_Waypoint {
                action = QUOTE(call FUNC(openDialog));
                text = CSTRING(Context_Save);
                conditionShow = "selectedWaypoint";
                value = 0;
            };
        };
    };
};

class ctrlMenuStrip;
class Display3DEN {
    class Controls {
        class MenuStrip: ctrlMenuStrip {
            class Items {
                class TBD_Tools_Menu {
                    items[] += {"TBD_Menu_Separator", "TBD_Library_Btn_Open"};
                };
                class TBD_Library_Btn_Open {
                    text = CSTRING(Menu_Open);
                    action = QUOTE(call FUNC(openDialog));
                    picture = "\a3\3DEN\Data\Displays\Display3DEN\ToolBar\open_ca.paa";
                };
            };
        };
    };
};

#include "ui\dialog.hpp"
