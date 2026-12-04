//! Sweet Markers (`swt_markers_a3`) briefing compiler modules.

pub mod briefing_compiler;
pub mod marker_emitters;
pub mod polyline_and_label_layout;
pub mod vanilla_marker_tables;

pub use briefing_compiler::{
    CompiledSweetMarkers, MAX_SWT_ITEMS, compile_sweet_markers, format_swt_clipboard_array,
};
pub use polyline_and_label_layout::{
    DEFAULT_LINE_PITCH_M, SwtItem, SwtScale, audit_swt_text_overlaps, deconflict_cards,
    rdp_simplify, sanitize_swt_text,
};
pub use vanilla_marker_tables::{SweetMarkerTables, default_vanilla_marker_tables};
