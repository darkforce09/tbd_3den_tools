//! Per-instance Arma 3 `.rpt` log discovery, incremental tailing, filtering, and script-error detection.

use crate::resources::WorldResources;
use crate::resources::env_config::arma3_rpt_dir;
use std::fs::{self, File};
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::time::SystemTime;
use tbd_protocol::messages::session_control::{ReadRptRequest, ReadRptResponse};
use tbd_protocol::{ErrorCode, ProtocolError};

const DEFAULT_TAIL_LINES: usize = 200;
const MAX_TAIL_LINES: usize = 2000;
const MAX_READ_BYTES: u64 = 4 * 1024 * 1024;

/// Resolves and reads this Arma 3 instance's `.rpt` log file according to `req`.
pub(crate) fn read_instance_rpt(
    resources: &WorldResources,
    req: &ReadRptRequest,
) -> Result<ReadRptResponse, ProtocolError> {
    let rpt_path = resolve_instance_rpt_path(resources)?;
    read_rpt_file(&rpt_path, req)
}

/// Resolves the `.rpt` file belonging to this Arma 3 process, caching exact sentinel matches.
pub(crate) fn resolve_instance_rpt_path(
    resources: &WorldResources,
) -> Result<PathBuf, ProtocolError> {
    if let Some(cached) = resources.bridge_rpc.resolved_rpt_path()
        && cached.is_file()
    {
        return Ok(cached);
    }

    let rpt_dir = arma3_rpt_dir().ok_or_else(|| {
        ProtocolError::new(
            ErrorCode::NotFound,
            "could not resolve Arma 3 RPT directory (LOCALAPPDATA / TBD_ARMA3_RPT_DIR unavailable)",
        )
    })?;

    let candidates = sorted_rpt_files(&rpt_dir)?;
    if candidates.is_empty() {
        return Err(ProtocolError::new(
            ErrorCode::NotFound,
            format!("no .rpt files found in '{}'", rpt_dir.display()),
        ));
    }

    let instance_id = resources.bridge_rpc.instance_id();
    let sentinel = format!("[TBD_AI_BRIDGE] instance_id={instance_id}");
    for path in candidates.iter().take(16) {
        if file_contains_sentinel(path, &sentinel) {
            resources
                .bridge_rpc
                .set_resolved_rpt_path(Some(path.clone()));
            return Ok(path.clone());
        }
    }

    // Fallback to the newest .rpt without caching so a subsequent read still locks onto the sentinel.
    Ok(candidates[0].clone())
}

fn sorted_rpt_files(dir: &Path) -> Result<Vec<PathBuf>, ProtocolError> {
    let entries = fs::read_dir(dir).map_err(|e| {
        ProtocolError::new(
            ErrorCode::NotFound,
            format!("failed to read RPT directory '{}': {e}", dir.display()),
        )
    })?;

    let mut files: Vec<(SystemTime, PathBuf)> = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        let is_rpt = path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("rpt"));
        if !is_rpt || !path.is_file() {
            continue;
        }
        let mtime = entry
            .metadata()
            .and_then(|m| m.modified())
            .unwrap_or(SystemTime::UNIX_EPOCH);
        files.push((mtime, path));
    }

    files.sort_by_key(|a| std::cmp::Reverse(a.0));
    Ok(files.into_iter().map(|(_, p)| p).collect())
}

fn file_contains_sentinel(path: &Path, sentinel: &str) -> bool {
    let Ok(mut file) = File::open(path) else {
        return false;
    };
    let Ok(meta) = file.metadata() else {
        return false;
    };
    let len = meta.len();
    let read_start = len.saturating_sub(MAX_READ_BYTES);
    if read_start > 0 && file.seek(SeekFrom::Start(read_start)).is_err() {
        return false;
    }
    let mut buf = Vec::new();
    if file.read_to_end(&mut buf).is_err() {
        return false;
    }
    let text = String::from_utf8_lossy(&buf);
    text.contains(sentinel)
}

fn read_rpt_file(path: &Path, req: &ReadRptRequest) -> Result<ReadRptResponse, ProtocolError> {
    let mut file = File::open(path).map_err(|e| {
        ProtocolError::new(
            ErrorCode::InternalError,
            format!("failed to open RPT file '{}': {e}", path.display()),
        )
    })?;
    let file_size = file
        .metadata()
        .map_err(|e| ProtocolError::new(ErrorCode::InternalError, e.to_string()))?
        .len();

    let start_offset = match req.since_offset {
        Some(offset) if offset <= file_size => offset,
        Some(_) => 0,
        None => file_size.saturating_sub(MAX_READ_BYTES),
    };

    if start_offset > 0 {
        file.seek(SeekFrom::Start(start_offset))
            .map_err(|e| ProtocolError::new(ErrorCode::InternalError, e.to_string()))?;
    }

    let mut raw = Vec::new();
    file.read_to_end(&mut raw)
        .map_err(|e| ProtocolError::new(ErrorCode::InternalError, e.to_string()))?;
    let next_offset = start_offset.saturating_add(raw.len() as u64);

    let text = String::from_utf8_lossy(&raw);
    let mut all_lines: Vec<String> = text
        .lines()
        .map(|line| line.trim_end_matches('\r').to_string())
        .collect();

    if req.since_offset.is_none() {
        let cap = req
            .tail_lines
            .unwrap_or(DEFAULT_TAIL_LINES)
            .clamp(1, MAX_TAIL_LINES);
        if all_lines.len() > cap {
            all_lines = all_lines.split_off(all_lines.len() - cap);
        }
    }

    let script_errors: Vec<String> = all_lines
        .iter()
        .filter(|line| is_script_error_line(line))
        .cloned()
        .collect();

    let filter = req.contains.as_deref().filter(|s| !s.is_empty());
    let lines: Vec<String> = all_lines
        .into_iter()
        .filter(|line| {
            if req.errors_only && !is_script_error_line(line) {
                return false;
            }
            if let Some(needle) = filter
                && !line.contains(needle)
            {
                return false;
            }
            true
        })
        .collect();

    Ok(ReadRptResponse {
        rpt_path: path.display().to_string(),
        file_size,
        next_offset,
        total_matched_lines: lines.len(),
        lines,
        script_errors,
    })
}

fn is_script_error_line(line: &str) -> bool {
    line.contains("Error in expression")
        || line.contains("Error position:")
        || line.contains("Error Generic error in expression")
        || line.contains("Error Undefined variable in expression")
        || line.contains("Error Type ")
        || line.contains("Error Missing ")
        || line.contains("Error Invalid number")
        || line.contains("Error Zero divisor")
        || line.contains("[ERROR]")
}
