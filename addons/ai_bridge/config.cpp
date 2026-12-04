#include "script_component.hpp"

class CfgPatches {
    class ADDON {
        name = QUOTE(ADDON);
        units[] = {};
        weapons[] = {};
        requiredVersion = REQUIRED_VERSION;
        requiredAddons[] = {"3den", "cba_xeh", "tbd_3den_tools_main", "tbd_3den_tools_cso", "tbd_3den_tools_library"};
        author = "Darkforce";
        authors[] = {"Darkforce"};
        VERSION_CONFIG;
    };
};

#include "CfgEventHandlers.hpp"

class Cfg3DEN {
    class EventHandlers {
        class ADDON {
            init = QUOTE(call (uiNamespace getVariable 'FUNC(init3DEN)'));
            onTerrainNew = QUOTE(call (uiNamespace getVariable 'FUNC(init3DEN)'));
            onMissionNew = QUOTE(call (uiNamespace getVariable 'FUNC(init3DEN)'));
            onMissionLoad = QUOTE(call (uiNamespace getVariable 'FUNC(init3DEN)'));
            onSelectionChange = QUOTE([false] call (uiNamespace getVariable 'FUNC(pushContext)'));
            onWidgetArea = QUOTE([false] call (uiNamespace getVariable 'FUNC(pushContext)'));
            onMissionSave = QUOTE(call (uiNamespace getVariable 'FUNC(stashOverlayForPlay)'));
            onMissionPreview = QUOTE(call (uiNamespace getVariable 'FUNC(stashOverlayForPlay)'));
            onMissionPreviewEnd = QUOTE(call (uiNamespace getVariable 'FUNC(init3DEN)'); call (uiNamespace getVariable 'FUNC(restoreStashedOverlay)'));
        };
    };
};

class ctrlMenu;
class ctrlMenuStrip;
class Display3DEN {
    class Controls {
        class MenuStrip: ctrlMenuStrip {
            class Items {
                class TBD_Tools_Menu {
                    items[] += {"TBD_Menu_Separator", "TBD_AI_Bridge_Submenu"};
                };
                class TBD_AI_Bridge_Submenu {
                    text = CSTRING(Menu_Submenu);
                    items[] = {
                        "TBD_AI_Btn_Ask",
                        "TBD_AI_Btn_Focus400",
                        "TBD_AI_Btn_Clear",
                        "TBD_Menu_Separator",
                        "TBD_AI_Btn_Status"
                    };
                };
                class TBD_AI_Btn_Ask {
                    text = CSTRING(Menu_Ask);
                    action = QUOTE([ARR_2('',false)] call FUNC(openAskDialog));
                    picture = "\a3\3DEN\Data\Displays\Display3DEN\EntityMenu\arsenal_ca.paa";
                };
                class TBD_AI_Btn_Focus400 {
                    text = CSTRING(Menu_Focus400);
                    action = QUOTE([ARR_6([],200,200,0,[],true)] call FUNC(setFocusZone));
                    picture = "\a3\3DEN\Data\Displays\Display3DEN\ToolBar\map_off_ca.paa";
                };
                class TBD_AI_Btn_Clear {
                    text = CSTRING(Menu_Clear);
                    action = QUOTE([true] call FUNC(clearOverlay));
                    picture = "\a3\3DEN\Data\Displays\Display3DEN\PanelLeft\entityList_delete_ca.paa";
                };
                class TBD_AI_Btn_Status {
                    text = CSTRING(Menu_Status);
                    action = QUOTE(call FUNC(showBridgeStatus));
                    picture = "\a3\3DEN\Data\Displays\Display3DEN\ToolBar\help_tutorial_ca.paa";
                };
            };
        };
    };

    class ContextMenu: ctrlMenu {
        class Items {
            items[] += {"TBD_AI_Context_Separator", "TBD_AI_Context_Root"};

            class TBD_AI_Context_Separator {
                value = 0;
            };

            class TBD_AI_Context_Root {
                text = CSTRING(Context_Root);
                picture = "\a3\3DEN\Data\Displays\Display3DEN\EntityMenu\arsenal_ca.paa";
                items[] = {
                    "TBD_AI_Context_AskPrompt",
                    "TBD_AI_Context_Separator",
                    "TBD_AI_Context_Analyze",
                    "TBD_AI_Context_Route",
                    "TBD_AI_Context_Overwatch",
                    "TBD_AI_Context_FocusAsk"
                };
                conditionShow = "1";
                value = 0;
            };

            class TBD_AI_Context_AskPrompt {
                text = CSTRING(Context_AskPrompt);
                action = QUOTE([ARR_2('',false)] call FUNC(openAskDialog));
                conditionShow = "1";
                opensNewWindow = 1;
                value = 0;
            };

            class TBD_AI_Context_Analyze {
                text = CSTRING(Context_Analyze);
                action = QUOTE([ARR_3('','active','analyze')] call FUNC(sendAskEvent));
                conditionShow = "1";
                value = 0;
            };

            class TBD_AI_Context_Route {
                text = CSTRING(Context_Route);
                action = QUOTE([ARR_3('','active','route')] call FUNC(sendAskEvent));
                conditionShow = "1";
                value = 0;
            };

            class TBD_AI_Context_Overwatch {
                text = CSTRING(Context_Overwatch);
                action = QUOTE([ARR_3('','active','overwatch')] call FUNC(sendAskEvent));
                conditionShow = "1";
                value = 0;
            };

            class TBD_AI_Context_FocusAsk {
                text = CSTRING(Context_FocusAsk);
                action = QUOTE([ARR_2('',true)] call FUNC(openAskDialog));
                conditionShow = "1";
                opensNewWindow = 1;
                value = 0;
            };
        };
    };
};

#include "ui\dialog.hpp"
