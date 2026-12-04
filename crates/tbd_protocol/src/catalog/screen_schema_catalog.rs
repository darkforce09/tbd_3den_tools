//! JSON Schema catalog section for the screen subsystems (`editor` menu and asset
//! browser, `attributes`, `menu`, `settings`), nested in the IPC protocol catalog.

use crate::messages::attributes::{
    AttributesDialogRequest, AttributesDialogResponse, AttributesGetRequest, AttributesGetResponse,
    AttributesListRequest, AttributesListResponse, AttributesSetRequest, AttributesSetResponse,
};
use crate::messages::editor::{
    EditorAssetBrowserRequest, EditorAssetBrowserResponse, EditorInvokeMenuRequest,
    EditorInvokeMenuResponse, EditorListMenuRequest, EditorMenuResponse, EditorSetAssetModeRequest,
    EditorSetAssetModeResponse,
};
use crate::messages::menu::{
    MenuActivateRequest, MenuActivateResponse, MenuGetStateRequest, MenuServerBrowserRequest,
    MenuServerBrowserResponse, MenuStateResponse,
};
use crate::messages::settings::{
    SettingsGetRequest, SettingsGetResponse, SettingsListCategoriesRequest,
    SettingsListCategoriesResponse, SettingsSetRequest, SettingsSetResponse,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Request and response payloads of the screen subsystems.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct ScreenSchemaCatalog {
    /// `editor.list_menu` request parameters.
    pub editor_list_menu_request: EditorListMenuRequest,
    /// `editor.list_menu` response payload.
    pub editor_menu_response: EditorMenuResponse,
    /// `editor.invoke_menu` request parameters.
    pub editor_invoke_menu_request: EditorInvokeMenuRequest,
    /// `editor.invoke_menu` response payload.
    pub editor_invoke_menu_response: EditorInvokeMenuResponse,
    /// `editor.get_asset_browser` request parameters.
    pub editor_asset_browser_request: EditorAssetBrowserRequest,
    /// `editor.get_asset_browser` response payload.
    pub editor_asset_browser_response: EditorAssetBrowserResponse,
    /// `editor.set_asset_mode` request parameters.
    pub editor_set_asset_mode_request: EditorSetAssetModeRequest,
    /// `editor.set_asset_mode` response payload.
    pub editor_set_asset_mode_response: EditorSetAssetModeResponse,
    /// `attributes.list` request parameters.
    pub attributes_list_request: AttributesListRequest,
    /// `attributes.list` response payload.
    pub attributes_list_response: AttributesListResponse,
    /// `attributes.get` request parameters.
    pub attributes_get_request: AttributesGetRequest,
    /// `attributes.get` response payload.
    pub attributes_get_response: AttributesGetResponse,
    /// `attributes.set` request parameters.
    pub attributes_set_request: AttributesSetRequest,
    /// `attributes.set` response payload.
    pub attributes_set_response: AttributesSetResponse,
    /// `attributes.dialog` request parameters.
    pub attributes_dialog_request: AttributesDialogRequest,
    /// `attributes.dialog` response payload.
    pub attributes_dialog_response: AttributesDialogResponse,
    /// `menu.get_state` request parameters.
    pub menu_get_state_request: MenuGetStateRequest,
    /// `menu.get_state` response payload.
    pub menu_state_response: MenuStateResponse,
    /// `menu.activate` request parameters.
    pub menu_activate_request: MenuActivateRequest,
    /// `menu.activate` response payload.
    pub menu_activate_response: MenuActivateResponse,
    /// `menu.server_browser` request parameters.
    pub menu_server_browser_request: MenuServerBrowserRequest,
    /// `menu.server_browser` response payload.
    pub menu_server_browser_response: MenuServerBrowserResponse,
    /// `settings.list_categories` request parameters.
    pub settings_list_categories_request: SettingsListCategoriesRequest,
    /// `settings.list_categories` response payload.
    pub settings_list_categories_response: SettingsListCategoriesResponse,
    /// `settings.get` request parameters.
    pub settings_get_request: SettingsGetRequest,
    /// `settings.get` response payload.
    pub settings_get_response: SettingsGetResponse,
    /// `settings.set` request parameters.
    pub settings_set_request: SettingsSetRequest,
    /// `settings.set` response payload.
    pub settings_set_response: SettingsSetResponse,
}
