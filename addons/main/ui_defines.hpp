#ifndef TBD_3DEN_TOOLS_UI_DEFINES_HPP
#define TBD_3DEN_TOOLS_UI_DEFINES_HPP

// Control types
#define TBD_CT_STATIC           0
#define TBD_CT_BUTTON           1
#define TBD_CT_EDIT             2
#define TBD_CT_TREE             12
#define TBD_CT_STRUCTURED_TEXT  13
#define TBD_CT_SHORTCUTBUTTON   16

// Static styles
#define TBD_ST_LEFT             0x00
#define TBD_ST_RIGHT            0x01
#define TBD_ST_CENTER           0x02
#define TBD_ST_VCENTER          0x0C
#define TBD_ST_PICTURE          0x30
#define TBD_ST_FRAME            0x40
#define TBD_ST_KEEP_ASPECT      0x800

// Theme palette
#define TBD_COL_BG              {0.102, 0.122, 0.149, 1}
#define TBD_COL_BG_LIGHT        {0.141, 0.165, 0.2, 1}
#define TBD_COL_PRIMARY         {0, 0.45, 0.85, 1}
#define TBD_COL_BTN_SAVE        {0.26, 0.63, 0.28, 1}
#define TBD_COL_BTN_LOAD        {0.2, 0.46, 0.76, 1}
#define TBD_COL_TEXT            {1, 1, 1, 1}
#define TBD_COL_TEXT_SUB        {0.7, 0.7, 0.7, 1}

// Theme fonts
#define TBD_FONT_MAIN           "RobotoCondensed"
#define TBD_FONT_LIGHT          "RobotoCondensedLight"
#define TBD_FONT_BOLD           "RobotoCondensedBold"

#ifdef TBD_DEFINE_RSC_CLASSES
class RscText;
class RscStructuredText;
class RscEdit;
class RscTree;
class RscButton;

// Prefixed base control classes (scoped under TBD_Rsc* so vanilla Rsc* classes are never mutated)
class TBD_RscText: RscText {
    deletable = 0;
    fade = 0;
    access = 0;
    type = TBD_CT_STATIC;
    idc = -1;
    colorBackground[] = {0, 0, 0, 0};
    colorText[] = TBD_COL_TEXT;
    text = "";
    fixedWidth = 0;
    x = 0;
    y = 0;
    h = 0.037;
    w = 0.3;
    style = TBD_ST_LEFT;
    shadow = 1;
    colorShadow[] = {0, 0, 0, 0.5};
    font = TBD_FONT_MAIN;
    sizeEx = "(((((safezoneW / safezoneH) min 1.2) / 1.2) / 25) * 1)";
    linespacing = 1;
    tooltipColorText[] = {1, 1, 1, 1};
    tooltipColorBox[] = {1, 1, 1, 1};
    tooltipColorShade[] = {0, 0, 0, 0.65};
};

class TBD_RscStructuredText: RscStructuredText {
    deletable = 0;
    fade = 0;
    access = 0;
    type = TBD_CT_STRUCTURED_TEXT;
    idc = -1;
    style = TBD_ST_LEFT;
    colorBackground[] = {0, 0, 0, 0};
    x = 0;
    y = 0;
    h = 0.035;
    w = 0.1;
    text = "";
    size = "(((((safezoneW / safezoneH) min 1.2) / 1.2) / 25) * 1)";
    colorText[] = {1, 1, 1, 1};
    shadow = 1;
    class Attributes {
        font = TBD_FONT_MAIN;
        color = "#ffffff";
        colorLink = "#D09B43";
        align = "left";
        shadow = 1;
    };
};

class TBD_RscEdit: RscEdit {
    deletable = 0;
    fade = 0;
    access = 0;
    type = TBD_CT_EDIT;
    x = 0;
    y = 0;
    h = 0.04;
    w = 0.2;
    colorBackground[] = {0, 0, 0, 0};
    colorText[] = {0.95, 0.95, 0.95, 1};
    colorDisabled[] = {1, 1, 1, 0.25};
    colorSelection[] = TBD_COL_PRIMARY;
    autocomplete = "";
    text = "";
    size = 0.2;
    style = TBD_ST_FRAME;
    font = TBD_FONT_MAIN;
    shadow = 2;
    sizeEx = "(((((safezoneW / safezoneH) min 1.2) / 1.2) / 25) * 1)";
    canModify = 1;
    tooltipColorText[] = {1, 1, 1, 1};
    tooltipColorBox[] = {1, 1, 1, 1};
    tooltipColorShade[] = {0, 0, 0, 0.65};
};

class TBD_RscTree: RscTree {
    deletable = 0;
    fade = 0;
    access = 0;
    type = TBD_CT_TREE;
    x = 0;
    y = 0;
    w = 0.1;
    h = 0.2;
    style = TBD_ST_LEFT;
    font = TBD_FONT_MAIN;
    sizeEx = "(((((safezoneW / safezoneH) min 1.2) / 1.2) / 25) * 1)";
    expandedTexture = "A3\ui_f\data\gui\rsccommon\rsctree\expandedTexture_ca.paa";
    hiddenTexture = "A3\ui_f\data\gui\rsccommon\rsctree\hiddenTexture_ca.paa";
    rowHeight = 0.0439091;
    color[] = {1, 1, 1, 1};
    colorSelect[] = {1, 1, 1, 0.7};
    colorBackground[] = {0, 0, 0, 0};
    colorSelectBackground[] = {0, 0, 0, 0.5};
    colorBorder[] = {0, 0, 0, 0};
    borderSize = 0;
    colorText[] = {1, 1, 1, 1};
    colorSelectText[] = {1, 1, 1, 1};
    colorDisabled[] = {1, 1, 1, 0.25};
    colorLines[] = {1, 1, 1, 0.5};
    colorMarked[] = {0.2, 0.3, 0.7, 1};
    colorMarkedSelected[] = {0, 0.5, 0.5, 1};
    colorMarkedText[] = {0, 0, 0, 1};
    colorMarkedSelectedText[] = {0, 0, 0, 1};
    colorPicture[] = {1, 1, 1, 1};
    colorPictureSelected[] = {1, 1, 1, 1};
    colorPictureDisabled[] = {1, 1, 1, 0.25};
    colorPictureRight[] = {1, 1, 1, 1};
    colorPictureRightSelected[] = {1, 1, 1, 1};
    colorPictureRightDisabled[] = {1, 1, 1, 0.25};
    colorArrow[] = {1, 1, 1, 1};
    multiselectEnabled = 0;
    maxHistoryDelay = 1;
    disableKeyboardSearch = 0;
    shadow = 0;
    tooltipColorText[] = {1, 1, 1, 1};
    tooltipColorBox[] = {1, 1, 1, 1};
    tooltipColorShade[] = {0, 0, 0, 0.65};
    class ScrollBar {
        color[] = {1, 1, 1, 0.6};
        colorActive[] = {1, 1, 1, 1};
        colorDisabled[] = {1, 1, 1, 0.3};
        thumb = "\A3\ui_f\data\gui\cfg\scrollbar\thumb_ca.paa";
        arrowEmpty = "\A3\ui_f\data\gui\cfg\scrollbar\arrowEmpty_ca.paa";
        arrowFull = "\A3\ui_f\data\gui\cfg\scrollbar\arrowFull_ca.paa";
        border = "\A3\ui_f\data\gui\cfg\scrollbar\border_ca.paa";
        shadow = 0;
        scrollSpeed = 0.06;
        width = 0;
        height = 0;
        autoScrollEnabled = 0;
        autoScrollSpeed = -1;
        autoScrollDelay = 5;
        autoScrollRewind = 0;
    };
};

class TBD_RscButton: RscButton {
    deletable = 0;
    fade = 0;
    access = 0;
    type = TBD_CT_BUTTON;
    text = "";
    colorText[] = {1, 1, 1, 1};
    colorDisabled[] = {1, 1, 1, 0.25};
    colorBackground[] = {0, 0, 0, 0.5};
    colorBackgroundDisabled[] = {0, 0, 0, 0.5};
    colorBackgroundActive[] = {0, 0, 0, 1};
    colorFocused[] = {0, 0, 0, 1};
    colorShadow[] = {0, 0, 0, 0};
    colorBorder[] = {0, 0, 0, 1};
    soundEnter[] = {"\A3\ui_f\data\sound\RscButton\soundEnter", 0.09, 1};
    soundPush[] = {"\A3\ui_f\data\sound\RscButton\soundPush", 0.09, 1};
    soundClick[] = {"\A3\ui_f\data\sound\RscButton\soundClick", 0.09, 1};
    soundEscape[] = {"\A3\ui_f\data\sound\RscButton\soundEscape", 0.09, 1};
    style = TBD_ST_CENTER;
    x = 0;
    y = 0;
    w = 0.095589;
    h = 0.039216;
    shadow = 2;
    font = TBD_FONT_MAIN;
    sizeEx = "(((((safezoneW / safezoneH) min 1.2) / 1.2) / 25) * 1)";
    offsetX = 0;
    offsetY = 0;
    offsetPressedX = 0;
    offsetPressedY = 0;
    borderSize = 0;
    tooltipColorText[] = {1, 1, 1, 1};
    tooltipColorBox[] = {1, 1, 1, 1};
    tooltipColorShade[] = {0, 0, 0, 0.65};
};
#else
#ifndef TBD_NO_RSC_EXTERNALS
class TBD_RscText;
class TBD_RscStructuredText;
class TBD_RscEdit;
class TBD_RscTree;
class TBD_RscButton;
#endif
#endif

#endif
