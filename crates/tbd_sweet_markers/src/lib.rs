//! Pure zero-I/O Sweet Markers (`swt_markers_a3`) briefing, route, tactical card,
//! and Squad/Vehicle ORBAT compiler for TBD 3den Tools.

#![forbid(unsafe_code)]
#![deny(missing_docs)]

pub mod compiler;
pub mod error;

#[cfg(test)]
mod tests;

pub use compiler::{
    CompiledSweetMarkers, DEFAULT_LINE_PITCH_M, MAX_SWT_ITEMS, SweetMarkerTables, SwtItem,
    SwtScale, audit_swt_text_overlaps, compile_sweet_markers, deconflict_cards,
    default_vanilla_marker_tables, format_swt_clipboard_array, rdp_simplify, sanitize_swt_text,
};
pub use error::{Result, SweetMarkersError};
