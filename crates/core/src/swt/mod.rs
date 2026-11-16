//! Sweet Markers (`swt_markers_a3`) briefing compiler, Ramer-Douglas-Peucker
//! route simplifier, and 2D AABB text-collision layout auditor.

pub mod compiler;
pub mod layout;

pub use compiler::{execute_export_swt, format_swt_clipboard_array, MAX_SWT_ITEMS};
pub use layout::{
    audit_swt_text_overlaps, deconflict_cards, rdp_simplify, sanitize_swt_text, SwtItem, SwtScale,
    DEFAULT_LINE_PITCH_M,
};
