//! Tool catalog entries for the deterministic screen subsystems: 3DEN menu bar and asset
//! browser (`editor.*`), `Cfg3DEN` attributes (`attributes.*`), menus (`menu.*`), and
//! options (`settings.*`).

use crate::catalog::ai_tool_registry::{AiToolDescriptor, tool};
use crate::messages::attributes::{
    AttributesDialogRequest, AttributesGetRequest, AttributesListRequest, AttributesSetRequest,
};
use crate::messages::editor::{
    EditorAssetBrowserRequest, EditorInvokeMenuRequest, EditorListMenuRequest,
    EditorSetAssetModeRequest,
};
use crate::messages::menu::{MenuActivateRequest, MenuGetStateRequest, MenuServerBrowserRequest};
use crate::messages::settings::{
    SettingsGetRequest, SettingsListCategoriesRequest, SettingsSetRequest,
};

/// Builds the screen subsystem tools, appended to the main catalog.
pub(crate) fn screen_tools() -> Vec<AiToolDescriptor> {
    vec![
        tool::<EditorListMenuRequest>(
            "editor_list_menu",
            "editor.list_menu",
            "Read the live 3DEN menu bar (every vanilla and modded menu and submenu item with class name, label, enabled and checked state) and the toolbar buttons.",
        ),
        tool::<EditorInvokeMenuRequest>(
            "editor_invoke_menu",
            "editor.invoke_menu",
            "Invoke a 3DEN menu bar item by class name or index path, or press a toolbar button by IDC, exactly as clicking it would.",
        ),
        tool::<EditorAssetBrowserRequest>(
            "editor_get_asset_browser",
            "editor.get_asset_browser",
            "Read the 3DEN right-panel asset browser: active edit mode and side/submode, every asset tree, and tree rows (folders and placeable class names from all loaded mods) with paging and search.",
        ),
        tool::<EditorSetAssetModeRequest>(
            "editor_set_asset_mode",
            "editor.set_asset_mode",
            "Switch the 3DEN asset browser to an edit mode (object, group, trigger, waypoint, module, marker) and submode, verified against the editor state.",
        ),
        tool::<AttributesListRequest>(
            "attributes_list",
            "attributes.list",
            "List 3DEN attribute scopes, or every attribute category of a mission section (Scenario, Intel, Multiplayer, GarbageCollection, Preferences, modded) or entity type with property key, label, tooltip, control kind, options, range, and current value.",
        ),
        tool::<AttributesGetRequest>(
            "attributes_get",
            "attributes.get",
            "Read current values of 3DEN mission or entity attributes by property key.",
        ),
        tool::<AttributesSetRequest>(
            "attributes_set",
            "attributes.set",
            "Set 3DEN mission or entity attributes by property key as one Ctrl+Z step; values are validated against the attribute's options and range and verified by re-reading.",
        ),
        tool::<AttributesDialogRequest>(
            "attributes_dialog",
            "attributes.dialog",
            "Drive the live 3DEN attributes dialog (open, inspect, set a row, confirm, cancel) for scripted mod attributes that only save through their own dialog controls.",
        ),
        tool::<MenuGetStateRequest>(
            "menu_get_state",
            "menu.get_state",
            "Read the current Arma 3 menu screen (main menu, server browser, pause menu, options, direct connect) with every button's class name, label, and enabled state, plus server list rows and details.",
        ),
        tool::<MenuActivateRequest>(
            "menu_activate",
            "menu.activate",
            "Press a menu button by class name or IDC (Singleplayer, Editor, Server Browser, Options, Exit, Resume, Respawn, Save, Abort, ...) and return the screen it leads to.",
        ),
        tool::<MenuServerBrowserRequest>(
            "menu_server_browser",
            "menu.server_browser",
            "Drive the server browser: switch tab, select or join a server row, or direct-connect to an IP and port with an optional password.",
        ),
        tool::<SettingsListCategoriesRequest>(
            "settings_list_categories",
            "settings.list_categories",
            "List the settings categories (video, audio, game, controls, CBA addon options) and whether each can be read on the current screen.",
        ),
        tool::<SettingsGetRequest>(
            "settings_get",
            "settings.get",
            "Read every setting of a category with key, label, kind, current value, options, and range (video, audio, game, key bindings, or CBA addon options).",
        ),
        tool::<SettingsSetRequest>(
            "settings_set",
            "settings.set",
            "Change settings of a category by key, validated against options and range, applied through the real options dialog (or the CBA settings API) and verified by re-reading.",
        ),
    ]
}
