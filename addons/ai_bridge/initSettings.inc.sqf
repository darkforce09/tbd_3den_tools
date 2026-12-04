[
    QGVAR(enabled),
    "CHECKBOX",
    [LSTRING(Setting_Enabled_Name), LSTRING(Setting_Enabled_Tip)],
    ["TBD 3den Tools", LSTRING(Setting_Category)],
    true,
    0,
    { call FUNC(configureBridge) }
] call CBA_fnc_addSetting;

[
    QGVAR(port),
    "EDITBOX",
    [LSTRING(Setting_Port_Name), LSTRING(Setting_Port_Tip)],
    ["TBD 3den Tools", LSTRING(Setting_Category)],
    "19833",
    0,
    { call FUNC(configureBridge) }
] call CBA_fnc_addSetting;

[
    QGVAR(autoCleanOverlayOnPlay),
    "CHECKBOX",
    [LSTRING(Setting_AutoClean_Name), LSTRING(Setting_AutoClean_Tip)],
    ["TBD 3den Tools", LSTRING(Setting_Category)],
    true,
    0,
    {}
] call CBA_fnc_addSetting;

[
    QGVAR(webhookUrl),
    "EDITBOX",
    [LSTRING(Setting_Webhook_Name), LSTRING(Setting_Webhook_Tip)],
    ["TBD 3den Tools", LSTRING(Setting_Category)],
    "",
    0,
    { call FUNC(configureBridge) }
] call CBA_fnc_addSetting;

[
    QGVAR(allowSqfEval),
    "CHECKBOX",
    [LSTRING(Setting_AllowSqfEval_Name), LSTRING(Setting_AllowSqfEval_Tip)],
    ["TBD 3den Tools", LSTRING(Setting_Category)],
    true,
    0,
    {}
] call CBA_fnc_addSetting;
