//! Convenience wrapper integrating [`tbd_agents::AgentHostHandle`] with Arma 3 callbacks.

use crate::resources::engine_callbacks::CallbackBridge;
use crate::resources::env_config::load_agent_launch_env;
use serde_json::json;
use std::path::Path;
use std::sync::Arc;
use tbd_agents::AgentHostHandle;
use tbd_storage::LogFingerprintCache;

/// Creates an [`AgentHostHandle`] wired to forward live ACP events through `callbacks`.
pub fn create_agent_host(root_dir: &Path, callbacks: CallbackBridge) -> AgentHostHandle {
    let launch_env = load_agent_launch_env(root_dir);
    let cache = LogFingerprintCache::new(root_dir);
    let host = AgentHostHandle::new(launch_env, Some(cache));
    host.set_event_hook(Some(Arc::new(move |ev| {
        let _ = callbacks.send_event(
            "agents.event",
            json!({
                "seq": ev.seq,
                "live_session_id": ev.live_session_id,
                "kind": ev.kind,
                "payload": ev.payload,
            }),
            None,
        );
    })));
    host
}
