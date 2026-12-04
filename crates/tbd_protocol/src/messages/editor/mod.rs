//! Request and response payloads for the `editor.*` live 3DEN inspection,
//! interactive probe, focus zone, tactical overlay, Sweet Markers (`swt_markers_a3`),
//! CSO-aware entity mutation, menu bar reflection, and asset browser subsystem.

pub mod asset_browser;
pub mod editor_context;
pub mod focus_zone;
pub mod map_overlay;
pub mod menu_reflection;
pub mod scene_mutations;
pub mod sweet_markers_export;

pub use asset_browser::{
    AssetTreeEntry, AssetTreeInfo, EditorAssetBrowserRequest, EditorAssetBrowserResponse,
    EditorAssetMode, EditorSetAssetModeRequest, EditorSetAssetModeResponse,
};
pub use editor_context::{
    CameraSnapshot, EditorContextSnapshot, GetContextRequest, LosProbeSnapshot, PlacedGroupSummary,
    PlacedMarkerSummary, PlacedObjectSummary, PlacedTriggerSummary, SelectedCounts,
    SelectedEntities, ViewshedProbeSnapshot,
};
pub use focus_zone::{
    FocusZone, FocusZoneShape, InspectZoneRequest, InspectZoneResponse, SetFocusZoneRequest,
    SetFocusZoneResponse,
};
pub use map_overlay::{
    ClearOverlayRequest, ClearOverlayResponse, DrawOverlayRequest, DrawOverlayResponse,
    OverlayComment, OverlayMarker, OverlayPolyline,
};
pub use menu_reflection::{
    EditorInvokeMenuRequest, EditorInvokeMenuResponse, EditorListMenuRequest, EditorMenuItem,
    EditorMenuResponse, EditorToolbarButton,
};
pub use scene_mutations::{
    AppliedOpResult, ApplyOpsRequest, ApplyOpsResponse, CsoPlacementFlags, EditorMutationOp,
};
pub use sweet_markers_export::{
    ExportSwtRequest, ExportSwtResponse, SwtCardLine, SwtCardSpec, SwtLabelOverlap, SwtOrbatEntry,
    SwtRouteSpec,
};
