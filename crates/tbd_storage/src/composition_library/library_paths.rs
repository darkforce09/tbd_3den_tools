//! Path normalization and safety validation for composition library keys.

use crate::error::{Result, StorageError};

/// Normalizes a composition library path for storage (`\` and `~` converted to `/`,
/// duplicate slashes collapsed, leading/trailing `/` stripped).
pub fn normalize_library_path(raw: &str) -> Result<String> {
    let unified: String = raw
        .chars()
        .map(|ch| if ch == '\\' || ch == '~' { '/' } else { ch })
        .collect();

    let segments: Vec<&str> = unified
        .split('/')
        .filter(|segment| !segment.is_empty())
        .collect();

    if segments.is_empty() {
        return Err(StorageError::InvalidPath(
            "composition path must not be empty".to_string(),
        ));
    }

    if segments.contains(&"..") {
        return Err(StorageError::InvalidPath(
            "composition path must not contain '..' segments".to_string(),
        ));
    }

    let normalized = segments.join("/");
    if normalized.len() > 256 {
        return Err(StorageError::InvalidPath(
            "composition path exceeds 256 bytes".to_string(),
        ));
    }

    Ok(normalized)
}
