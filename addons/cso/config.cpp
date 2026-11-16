#include "script_component.hpp"

class CfgPatches {
    class ADDON {
        name = QUOTE(ADDON);
        units[] = {};
        weapons[] = {};
        requiredVersion = REQUIRED_VERSION;
        requiredAddons[] = {"tbd_3den_tools_main"};
        author = "Darkforce";
        authors[] = {"Darkforce"};
        VERSION_CONFIG;
    };
};

#include "CfgEventHandlers.hpp"

class Cfg3DEN {
    class Object {
        class AttributeCategories {
            class StateSpecial {
                class Attributes {
                    // Class and property names are serialized directly into players' mission.sqm
                    // files and must never be renamed.
                    class CSObject {
                        displayName = CSTRING(Attr_CSObject_Display);
                        tooltip = CSTRING(Attr_CSObject_Tooltip);
                        property = "CSObject";
                        control = "Checkbox";
                        defaultValue = "false";
                    };
                    class CSO_Align {
                        displayName = CSTRING(Attr_Align_Display);
                        tooltip = CSTRING(Attr_Align_Tooltip);
                        property = "CSO_Align";
                        control = "Checkbox";
                        defaultValue = "false";
                    };
                    class CSO_Super {
                        displayName = CSTRING(Attr_Super_Display);
                        tooltip = CSTRING(Attr_Super_Tooltip);
                        property = "CSO_Super";
                        control = "Checkbox";
                        defaultValue = "false";
                    };
                    class CSO_Local {
                        displayName = CSTRING(Attr_Local_Display);
                        tooltip = CSTRING(Attr_Local_Tooltip);
                        property = "CSO_Local";
                        control = "Checkbox";
                        defaultValue = "true";
                    };
                };
            };
        };
    };

    class ContextMenu {
        class Items {
            class TBD_CSO_Context_Clip {
                action = QUOTE(call FUNC(openClipboardDialog));
                text = CSTRING(Context_Clip);
                conditionShow = "selectedObject";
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
                    items[] += {"TBD_CSO_Submenu"};
                };
                class TBD_CSO_Submenu {
                    text = CSTRING(Menu_Submenu);
                    items[] = {
                        "TBD_CSO_Btn_SelectAll",
                        "TBD_CSO_Btn_Logic",
                        "TBD_CSO_Btn_Clipboard",
                        "TBD_Menu_Separator",
                        "TBD_CSO_Btn_Delete",
                        "TBD_CSO_Btn_Restore",
                        "TBD_Menu_Separator",
                        "TBD_CSO_Btn_Help"
                    };
                };
                class TBD_CSO_Btn_SelectAll {
                    text = CSTRING(Menu_SelectAll);
                    action = QUOTE(call FUNC(selectMarked));
                    picture = "\a3\3DEN\Data\Displays\Display3DEN\search_start_ca.paa";
                };
                class TBD_CSO_Btn_Logic {
                    text = CSTRING(Menu_CreateLogic);
                    action = QUOTE(call FUNC(openCreateLogicDialog));
                    picture = "\a3\3DEN\Data\Displays\Display3DEN\PanelRight\modeModules_ca.paa";
                };
                class TBD_CSO_Btn_Clipboard {
                    text = CSTRING(Menu_Clipboard);
                    action = QUOTE(call FUNC(openClipboardDialog));
                    picture = "\a3\3DEN\Data\Displays\Display3DEN\PanelLeft\entityList_duplicate_ca.paa";
                };
                class TBD_CSO_Btn_Delete {
                    text = CSTRING(Menu_Delete);
                    action = QUOTE(call FUNC(openDeleteDialog));
                    picture = "\a3\3DEN\Data\Displays\Display3DEN\PanelLeft\entityList_delete_ca.paa";
                };
                class TBD_CSO_Btn_Restore {
                    text = CSTRING(Menu_Restore);
                    action = QUOTE(call FUNC(restoreFromLogic));
                    picture = "\a3\3DEN\Data\Cfg3DEN\History\pasteItems_ca.paa";
                };
                class TBD_CSO_Btn_Help {
                    text = CSTRING(Help_Title);
                    action = QUOTE(call FUNC(openHelpDialog));
                    picture = "\a3\3DEN\Data\Displays\Display3DEN\ToolBar\help_tutorial_ca.paa";
                };
            };
        };
    };
};
