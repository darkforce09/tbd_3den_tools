#define TBD_NO_RSC_EXTERNALS
#include "\z\tbd_3den_tools\addons\main\ui_defines.hpp"
#include "idcs.hpp"

class TBD_RscText;
class TBD_RscEdit;
class TBD_RscButton;

class TBD_AI_Ask_Dialog {
    idd = IDD_TBD_AI_ASK;
    movingenable = 0;
    enableSimulation = 1;

    class ControlsBackground {
        class MainBg: TBD_RscText {
            idc = -1;
            x = "safezoneX + 0.24 * safezoneW";
            y = "safezoneY + 0.34 * safezoneH";
            w = "0.52 * safezoneW";
            h = "0.26 * safezoneH";
            colorBackground[] = TBD_COL_BG;
        };

        class HeaderBg: TBD_RscText {
            idc = -1;
            x = "safezoneX + 0.24 * safezoneW";
            y = "safezoneY + 0.34 * safezoneH";
            w = "0.52 * safezoneW";
            h = "0.042 * safezoneH";
            colorBackground[] = TBD_COL_PRIMARY;
        };
    };

    class Controls {
        class HeaderTitle: TBD_RscText {
            idc = -1;
            text = CSTRING(Dialog_Title);
            font = TBD_FONT_BOLD;
            sizeEx = "(((((safezoneW / safezoneH) min 1.2) / 1.2) / 25) * 1.15)";
            x = "safezoneX + 0.248 * safezoneW";
            y = "safezoneY + 0.34 * safezoneH";
            w = "0.47 * safezoneW";
            h = "0.042 * safezoneH";
            colorText[] = TBD_COL_TEXT;
        };

        class ContextInfo: TBD_RscText {
            idc = IDC_TBD_AI_ASK_CONTEXT;
            text = "";
            font = TBD_FONT_MAIN;
            sizeEx = "(((((safezoneW / safezoneH) min 1.2) / 1.2) / 25) * 0.92)";
            x = "safezoneX + 0.252 * safezoneW";
            y = "safezoneY + 0.392 * safezoneH";
            w = "0.496 * safezoneW";
            h = "0.034 * safezoneH";
            colorText[] = {0.72, 0.88, 0.98, 1};
        };

        class HintLabel: TBD_RscText {
            idc = -1;
            text = CSTRING(Dialog_Hint);
            font = TBD_FONT_LIGHT;
            sizeEx = "(((((safezoneW / safezoneH) min 1.2) / 1.2) / 25) * 0.88)";
            x = "safezoneX + 0.252 * safezoneW";
            y = "safezoneY + 0.428 * safezoneH";
            w = "0.496 * safezoneW";
            h = "0.03 * safezoneH";
            colorText[] = TBD_COL_TEXT_SUB;
        };

        class PromptEdit: TBD_RscEdit {
            idc = IDC_TBD_AI_ASK_INPUT;
            x = "safezoneX + 0.252 * safezoneW";
            y = "safezoneY + 0.466 * safezoneH";
            w = "0.496 * safezoneW";
            h = "0.048 * safezoneH";
            colorBackground[] = TBD_COL_BG_LIGHT;
            colorText[] = TBD_COL_TEXT;
        };

        class BtnSend: TBD_RscButton {
            idc = IDC_TBD_AI_ASK_BTN_SEND;
            text = CSTRING(Btn_Send);
            x = "safezoneX + 0.252 * safezoneW";
            y = "safezoneY + 0.532 * safezoneH";
            w = "0.17 * safezoneW";
            h = "0.045 * safezoneH";
            colorBackground[] = TBD_COL_BTN_SAVE;
        };

        class BtnNewChat: TBD_RscButton {
            idc = IDC_TBD_AI_ASK_BTN_NEW;
            text = CSTRING(Btn_NewChat);
            x = "safezoneX + 0.432 * safezoneW";
            y = "safezoneY + 0.532 * safezoneH";
            w = "0.14 * safezoneW";
            h = "0.045 * safezoneH";
            colorBackground[] = TBD_COL_BTN_LOAD;
        };

        class BtnCancel: TBD_RscButton {
            idc = IDC_TBD_AI_ASK_BTN_CANCEL;
            text = CSTRING(Btn_Cancel);
            x = "safezoneX + 0.628 * safezoneW";
            y = "safezoneY + 0.532 * safezoneH";
            w = "0.12 * safezoneW";
            h = "0.045 * safezoneH";
            colorBackground[] = {0.35, 0.14, 0.14, 0.95};
            action = "closeDialog 2";
        };
    };
};
