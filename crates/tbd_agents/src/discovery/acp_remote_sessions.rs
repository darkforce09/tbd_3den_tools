//! Converts live ACP `session/list` records into unified [`DiscoveredSessionRecord`] entries.

use crate::state::{DiscoveredSessionRecord, RemoteSessionRecord};
use tbd_protocol::messages::agent_sessions::SessionSourceKind;

/// Converts cached remote ACP session records into [`DiscoveredSessionRecord`] entries.
pub fn remote_to_discovered(remote: &[RemoteSessionRecord]) -> Vec<DiscoveredSessionRecord> {
    remote
        .iter()
        .map(|r| DiscoveredSessionRecord {
            provider: r.provider.as_str().to_string(),
            session_id: r.session_id.clone(),
            title: r.title.clone(),
            cwd: r.cwd.clone(),
            started_at_epoch_s: r.updated_at_epoch_s,
            updated_at_epoch_s: r.updated_at_epoch_s,
            turn_count: 0,
            resumable: true,
            source: SessionSourceKind::AcpRemote,
            log_path: None,
        })
        .collect()
}
