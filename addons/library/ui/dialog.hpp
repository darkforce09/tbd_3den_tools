#include "\z\tbd_3den_tools\addons\main\ui_defines.hpp"
#include "idcs.hpp"

class TBD_Library_Dialog {
    idd = IDD_TBD_LIBRARY;
    movingenable = 0;
    enableSimulation = 1;

    class ControlsBackground {
        class MainBg: TBD_RscText {
            idc = -1;
            x = "safezoneX + 0.2 * safezoneW";
            y = "safezoneY + 0.2 * safezoneH";
            w = "0.6 * safezoneW";
            h = "0.6 * safezoneH";
            colorBackground[] = TBD_COL_BG;
        };

        class HeaderBg: TBD_RscText {
            idc = -1;
            x = "safezoneX + 0.2 * safezoneW";
            y = "safezoneY + 0.2 * safezoneH";
            w = "0.6 * safezoneW";
            h = "0.04 * safezoneH";
            colorBackground[] = TBD_COL_BG_LIGHT;
        };

        class FooterBg: TBD_RscText {
            idc = -1;
            x = "safezoneX + 0.2 * safezoneW";
            y = "safezoneY + 0.75 * safezoneH";
            w = "0.6 * safezoneW";
            h = "0.05 * safezoneH";
            colorBackground[] = TBD_COL_BG_LIGHT;
        };
    };

    class Controls {
        class Title: TBD_RscText {
            idc = -1;
            text = CSTRING(Dialog_Title);
            font = TBD_FONT_BOLD;
            sizeEx = "(((((safezoneW / safezoneH) min 1.2) / 1.2) / 25) * 1.5)";
            x = "safezoneX + 0.205 * safezoneW";
            y = "safezoneY + 0.2 * safezoneH";
            w = "0.6 * safezoneW - 0.04 * safezoneH";
            h = "0.04 * safezoneH";
            colorText[] = {0.9, 0.9, 0.9, 1};
            shadow = 1;
            style = TBD_ST_LEFT;
        };

        class CloseBtn: TBD_RscButton {
            idc = 2;
            text = "X";
            style = TBD_ST_CENTER;
            font = "PuristaBold";
            sizeEx = "(((((safezoneW / safezoneH) min 1.2) / 1.2) / 25) * 1)";
            x = "safezoneX + 0.795 * safezoneW - 0.032 * safezoneH";
            y = "safezoneY + 0.204 * safezoneH";
            w = "0.032 * safezoneH";
            h = "0.032 * safezoneH";
            colorBackground[] = {0, 0, 0, 0};
            colorBackgroundActive[] = {1, 0, 0, 1};
            colorFocused[] = {0, 0, 0, 0};
            colorText[] = {0.8, 0.8, 0.8, 1};
            colorShadow[] = {0, 0, 0, 0};
            colorBorder[] = {0, 0, 0, 0};
            shadow = 0;
            action = "closeDialog 0";
            tooltip = CSTRING(Tooltip_Close);
        };

        class SearchBar: TBD_RscEdit {
            idc = IDC_TBD_LIBRARY_SEARCH;
            x = "safezoneX + 0.205 * safezoneW";
            y = "safezoneY + 0.25 * safezoneH";
            w = "0.18 * safezoneW";
            h = 0.04;
            colorBackground[] = TBD_COL_BG_LIGHT;
            style = TBD_ST_FRAME + TBD_ST_VCENTER;
            text = CSTRING(Search_Placeholder);
            colorText[] = TBD_COL_TEXT_SUB;
            font = TBD_FONT_MAIN;
            shadow = 0;
            tooltip = CSTRING(Search_Placeholder);
            onKeyUp = QUOTE(_this call FUNC(onSearch););
        };

        class NewFolderVisual: TBD_RscStructuredText {
            idc = -1;
            x = "safezoneX + 0.575 * safezoneW";
            y = "safezoneY + 0.24 * safezoneH + (0.06 * safezoneH - 0.05)/2";
            w = "0.12 * safezoneW";
            h = 0.05;
            colorBackground[] = {0, 0, 0, 0};
            text = "<t align='left' valign='middle' shadow='0'><img image='\a3\3DEN\Data\Displays\Display3DEN\PanelLeft\entityList_layer_ca.paa' size='1.3' /> <t color='#cccccc' size='1.2'>New Folder</t></t>";
        };

        class BtnNewFolder: TBD_RscButton {
            idc = IDC_TBD_LIBRARY_BTN_NEW_FOLDER;
            text = "";
            x = "safezoneX + 0.575 * safezoneW";
            y = "safezoneY + 0.24 * safezoneH + (0.06 * safezoneH - 0.05)/2";
            w = "0.12 * safezoneW";
            h = 0.05;
            colorBackground[] = {0, 0, 0, 0};
            colorBackgroundActive[] = {1, 1, 1, 0.05};
            colorText[] = {0, 0, 0, 0};
            colorBorder[] = {0, 0, 0, 0};
            shadow = 0;
            tooltip = CSTRING(Tooltip_NewFolder);
            onButtonClick = QUOTE([ctrlParent (_this select 0)] call FUNC(createFolder););
        };

        class DeleteVisual: TBD_RscStructuredText {
            idc = -1;
            x = "safezoneX + 0.7 * safezoneW";
            y = "safezoneY + 0.24 * safezoneH + (0.06 * safezoneH - 0.05)/2";
            w = "0.1 * safezoneW";
            h = 0.05;
            colorBackground[] = {0, 0, 0, 0};
            text = "<t align='left' valign='middle' shadow='0'><img image='\a3\3DEN\Data\Displays\Display3DEN\PanelLeft\entityList_delete_ca.paa' size='1.3' /> <t color='#ff5555' size='1.2'>Delete</t></t>";
            enable = 0;
        };

        class BtnDelete: TBD_RscButton {
            idc = IDC_TBD_LIBRARY_BTN_DELETE;
            text = "";
            x = "safezoneX + 0.7 * safezoneW";
            y = "safezoneY + 0.24 * safezoneH + (0.06 * safezoneH - 0.05)/2";
            w = "0.1 * safezoneW";
            h = 0.05;
            colorBackground[] = {0, 0, 0, 0};
            colorBackgroundActive[] = {1, 0.2, 0.2, 0.1};
            colorText[] = {0, 0, 0, 0};
            colorBorder[] = {0, 0, 0, 0};
            shadow = 0;
            tooltip = CSTRING(Tooltip_Delete);
            onButtonClick = QUOTE([ctrlParent (_this select 0)] call FUNC(deleteSelection););
        };

        class FileTree: TBD_RscTree {
            idc = IDC_TBD_LIBRARY_TREE;
            x = "safezoneX + 0.205 * safezoneW";
            y = "safezoneY + 0.3 * safezoneH + 0.005 * safezoneW";
            w = "0.3525 * safezoneW";
            h = "0.45 * safezoneH - 0.01 * safezoneW";
            colorBackground[] = TBD_COL_BG_LIGHT;
            colorSelect[] = TBD_COL_BTN_LOAD;
            colorSelectBackground[] = {1, 1, 1, 0.05};
            colorBorder[] = {1, 1, 1, 0.1};
            onTreeSelChanged = QUOTE(_this call FUNC(onTreeSelChanged););
        };

        class DetailsBg: TBD_RscText {
            idc = -1;
            x = "safezoneX + 0.5625 * safezoneW";
            y = "safezoneY + 0.3 * safezoneH + 0.005 * safezoneW";
            w = "0.2325 * safezoneW";
            h = "0.45 * safezoneH - 0.01 * safezoneW";
            colorBackground[] = TBD_COL_BG_LIGHT;
        };

        class DetailsTitle: TBD_RscText {
            idc = -1;
            text = CSTRING(Details_Title);
            font = TBD_FONT_BOLD;
            sizeEx = "(((((safezoneW / safezoneH) min 1.2) / 1.2) / 25) * 1.5)";
            x = "safezoneX + 0.5675 * safezoneW";
            y = "safezoneY + 0.3 * safezoneH + 0.01 * safezoneW";
            w = "0.225 * safezoneW";
            h = 0.04;
            colorText[] = {1, 1, 1, 1};
            shadow = 0;
        };

        class DetailsNameLabel: TBD_RscText {
            idc = -1;
            text = CSTRING(Details_NameLabel);
            font = TBD_FONT_MAIN;
            sizeEx = "(((((safezoneW / safezoneH) min 1.2) / 1.2) / 25) * 0.9)";
            x = "safezoneX + 0.5675 * safezoneW";
            y = "safezoneY + 0.3 * safezoneH + 0.01 * safezoneW + 0.05";
            w = "0.225 * safezoneW";
            h = 0.025;
            colorText[] = {0.6, 0.6, 0.6, 1};
            shadow = 0;
        };

        class DetailsNameEdit: TBD_RscEdit {
            idc = IDC_TBD_LIBRARY_DETAILS_NAME;
            x = "safezoneX + 0.5675 * safezoneW";
            y = "safezoneY + 0.3 * safezoneH + 0.01 * safezoneW + 0.08";
            w = "0.225 * safezoneW";
            h = 0.035;
            colorBackground[] = {0.1, 0.1, 0.1, 0.5};
            colorText[] = {1, 1, 1, 1};
            colorBorder[] = {1, 1, 1, 0.1};
            shadow = 0;
            sizeEx = "(((((safezoneW / safezoneH) min 1.2) / 1.2) / 25) * 1)";
            tooltip = CSTRING(Tooltip_Rename);
        };

        class DetailsGroup: TBD_RscStructuredText {
            idc = IDC_TBD_LIBRARY_DETAILS_INFO;
            x = "safezoneX + 0.5675 * safezoneW";
            y = "safezoneY + 0.3 * safezoneH + 0.01 * safezoneW + 0.13";
            w = "0.225 * safezoneW";
            h = "0.45 * safezoneH - 0.02 * safezoneW - 0.13";
            colorBackground[] = {0, 0, 0, 0};
            text = "";
        };

        class LabelName: TBD_RscText {
            idc = -1;
            text = CSTRING(Footer_NameLabel);
            x = "safezoneX + 0.205 * safezoneW";
            y = "safezoneY + 0.775 * safezoneH - 0.02";
            w = "0.12 * safezoneW";
            h = 0.04;
            colorText[] = {0.8, 0.8, 0.8, 1};
            sizeEx = 0.035;
            shadow = 0;
            style = TBD_ST_RIGHT + TBD_ST_VCENTER;
        };

        class InputName: TBD_RscEdit {
            idc = IDC_TBD_LIBRARY_INPUT_NAME;
            x = "safezoneX + 0.325 * safezoneW";
            y = "safezoneY + 0.775 * safezoneH - 0.02";
            w = "0.23 * safezoneW";
            h = 0.04;
            colorBackground[] = {0.1, 0.1, 0.1, 0.8};
            colorText[] = {1, 1, 1, 1};
            sizeEx = 0.035;
            shadow = 0;
            tooltip = CSTRING(Tooltip_EnterName);
        };

        class SaveVisual: TBD_RscStructuredText {
            idc = -1;
            x = "safezoneX + 0.575 * safezoneW";
            y = "safezoneY + 0.775 * safezoneH - 0.02";
            w = "0.12 * safezoneW";
            h = 0.04;
            colorBackground[] = {0.05, 0.05, 0.05, 1};
            text = "<t align='center' valign='middle' shadow='0'><img image='\a3\ui_f\data\gui\Rsc\RscDisplayArcadeMap\icon_save_ca.paa' size='1.0' /> SAVE</t>";
        };

        class BtnSave: TBD_RscButton {
            idc = IDC_TBD_LIBRARY_BTN_SAVE;
            text = "";
            x = "safezoneX + 0.575 * safezoneW";
            y = "safezoneY + 0.775 * safezoneH - 0.02";
            w = "0.12 * safezoneW";
            h = 0.04;
            colorBackground[] = {0, 0, 0, 0};
            colorBackgroundActive[] = {0.4, 0.6, 0.2, 0.1};
            colorText[] = {0, 0, 0, 0};
            colorBorder[] = {0.4, 0.6, 0.2, 1};
            shadow = 0;
            tooltip = CSTRING(Tooltip_Save);
            onButtonClick = QUOTE([ctrlParent (_this select 0)] call FUNC(saveComposition););
        };

        class LoadVisual: TBD_RscStructuredText {
            idc = -1;
            x = "safezoneX + 0.7 * safezoneW";
            y = "safezoneY + 0.775 * safezoneH - 0.02";
            w = "0.10 * safezoneW";
            h = 0.04;
            colorBackground[] = {0.05, 0.05, 0.05, 1};
            text = "<t align='center' valign='middle' shadow='0'><img image='\a3\3DEN\Data\Displays\Display3DEN\ToolBar\open_ca.paa' size='1.0' /> LOAD</t>";
        };

        class BtnLoad: TBD_RscButton {
            idc = IDC_TBD_LIBRARY_BTN_LOAD;
            text = "";
            x = "safezoneX + 0.7 * safezoneW";
            y = "safezoneY + 0.775 * safezoneH - 0.02";
            w = "0.10 * safezoneW";
            h = 0.04;
            colorBackground[] = {0, 0, 0, 0};
            colorBackgroundActive[] = {0.3, 0.5, 0.7, 0.1};
            colorText[] = {0, 0, 0, 0};
            colorBorder[] = {0.3, 0.5, 0.7, 1};
            shadow = 0;
            tooltip = CSTRING(Tooltip_Load);
            onButtonClick = QUOTE([ctrlParent (_this select 0)] call FUNC(loadComposition););
        };
    };
};
