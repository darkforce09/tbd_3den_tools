class Extended_PreStart_EventHandlers {
    class ADDON {
        init = QUOTE(call COMPILE_SCRIPT(XEH_preStart));
    };
};

class Extended_PreInit_EventHandlers {
    class ADDON {
        init = QUOTE(call COMPILE_SCRIPT(XEH_preInit));
    };
};

class Extended_PostInit_EventHandlers {
    class ADDON {
        init = QUOTE(call COMPILE_SCRIPT(XEH_postInit));
    };
};

class Extended_DisplayLoad_EventHandlers {
    class RscDisplayMain {
        ADDON = QUOTE(_this call (uiNamespace getVariable 'FUNC(attachDisplayBridge)'));
    };
    class Display3DEN {
        ADDON = QUOTE(_this call (uiNamespace getVariable 'FUNC(attachDisplayBridge)'));
    };
    class RscDisplayHostSettings {
        ADDON = QUOTE(_this call (uiNamespace getVariable 'FUNC(attachDisplayBridge)'));
    };
    class RscDisplayMultiplayerSetup {
        ADDON = QUOTE(_this call (uiNamespace getVariable 'FUNC(attachDisplayBridge)'));
    };
    class RscDisplayServerGetReady {
        ADDON = QUOTE(_this call (uiNamespace getVariable 'FUNC(attachDisplayBridge)'));
    };
    class RscDisplayClientGetReady {
        ADDON = QUOTE(_this call (uiNamespace getVariable 'FUNC(attachDisplayBridge)'));
    };
    class RscDisplayGetReady {
        ADDON = QUOTE(_this call (uiNamespace getVariable 'FUNC(attachDisplayBridge)'));
    };
    class RscDisplayMission {
        ADDON = QUOTE(_this call (uiNamespace getVariable 'FUNC(attachDisplayBridge)'));
    };
    class RscDisplayInterrupt {
        ADDON = QUOTE(_this call (uiNamespace getVariable 'FUNC(attachDisplayBridge)'));
    };
    class RscDisplayMPInterrupt {
        ADDON = QUOTE(_this call (uiNamespace getVariable 'FUNC(attachDisplayBridge)'));
    };
    class RscDisplayMultiplayer {
        ADDON = QUOTE(_this call (uiNamespace getVariable 'FUNC(attachDisplayBridge)'));
    };
    class RscDisplayIPAddress {
        ADDON = QUOTE(_this call (uiNamespace getVariable 'FUNC(attachDisplayBridge)'));
    };
    class RscDisplayPassword {
        ADDON = QUOTE(_this call (uiNamespace getVariable 'FUNC(attachDisplayBridge)'));
    };
    class RscDisplayOptions {
        ADDON = QUOTE(_this call (uiNamespace getVariable 'FUNC(attachDisplayBridge)'));
    };
    class RscDisplayOptionsVideo {
        ADDON = QUOTE(_this call (uiNamespace getVariable 'FUNC(attachDisplayBridge)'));
    };
    class RscDisplayOptionsAudio {
        ADDON = QUOTE(_this call (uiNamespace getVariable 'FUNC(attachDisplayBridge)'));
    };
    class RscDisplayGameOptions {
        ADDON = QUOTE(_this call (uiNamespace getVariable 'FUNC(attachDisplayBridge)'));
    };
    class RscDisplayConfigure {
        ADDON = QUOTE(_this call (uiNamespace getVariable 'FUNC(attachDisplayBridge)'));
    };
    class Display3DENEditAttributes {
        ADDON = QUOTE(_this call (uiNamespace getVariable 'FUNC(attachDisplayBridge)'));
    };
};
