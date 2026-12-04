//! Payloads for the `settings.*` video, audio, game, controls, and CBA Addon Options subsystem.

pub mod settings_control;

pub use settings_control::{
    SettingEntry, SettingKind, SettingOption, SettingSetResult, SettingValue, SettingsCategory,
    SettingsCategoryInfo, SettingsGetRequest, SettingsGetResponse, SettingsListCategoriesRequest,
    SettingsListCategoriesResponse, SettingsSetRequest, SettingsSetResponse,
};
