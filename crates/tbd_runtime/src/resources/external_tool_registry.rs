//! Revisioned registry of external mod AI tools, replaced as one set by SQF and
//! long-polled by MCP `list_changed` notifiers.

use parking_lot::{Condvar, Mutex};
use std::collections::BTreeMap;
use std::time::{Duration, Instant};
use tbd_protocol::catalog::{AiToolDescriptor, build_full_catalog};
use tbd_protocol::messages::ai_bridge::{
    EXTERNAL_TOOL_MAX_TIMEOUT_S, ExternalToolDescriptor, ExternalToolsResponse,
    is_valid_external_tool_name,
};

/// Longest accepted `wait_changed` block.
const MAX_WAIT_MS: u64 = 30_000;

struct RegistryInner {
    revision: u64,
    tools: Vec<ExternalToolDescriptor>,
}

/// Thread-safe external tool set with a revision counter that bumps only on real changes.
pub struct ExternalToolRegistry {
    inner: Mutex<RegistryInner>,
    cv: Condvar,
}

impl Default for ExternalToolRegistry {
    fn default() -> Self {
        Self::new()
    }
}

impl ExternalToolRegistry {
    /// Creates an empty registry at revision `0`.
    pub fn new() -> Self {
        Self {
            inner: Mutex::new(RegistryInner {
                revision: 0,
                tools: Vec::new(),
            }),
            cv: Condvar::new(),
        }
    }

    /// Validates `tools` and replaces the whole set. Later duplicates of a name win.
    /// Returns the revision, whether the set changed, and `"<name>: <reason>"` rejections.
    pub fn replace(&self, tools: Vec<ExternalToolDescriptor>) -> (u64, bool, Vec<String>) {
        let mut rejected = Vec::new();
        let mut by_name: BTreeMap<String, ExternalToolDescriptor> = BTreeMap::new();
        for mut tool in tools {
            if let Err(reason) = validate(&tool) {
                rejected.push(format!("{}: {reason}", tool.name));
                continue;
            }
            tool.timeout_s = tool.timeout_s.clamp(1, EXTERNAL_TOOL_MAX_TIMEOUT_S);
            by_name.insert(tool.name.clone(), tool);
        }
        let next: Vec<ExternalToolDescriptor> = by_name.into_values().collect();

        let mut inner = self.inner.lock();
        let changed = inner.tools != next;
        if changed {
            inner.tools = next;
            inner.revision += 1;
            self.cv.notify_all();
        }
        (inner.revision, changed, rejected)
    }

    /// Current revision and tool set.
    pub fn snapshot(&self) -> ExternalToolsResponse {
        let inner = self.inner.lock();
        ExternalToolsResponse {
            revision: inner.revision,
            tools: inner.tools.clone(),
        }
    }

    /// Looks up one tool by author name.
    pub fn get(&self, name: &str) -> Option<ExternalToolDescriptor> {
        self.inner
            .lock()
            .tools
            .iter()
            .find(|t| t.name == name)
            .cloned()
    }

    /// Blocks up to `timeout_ms` (capped at 30 s) until the revision differs from `since_revision`.
    pub fn wait_changed(&self, since_revision: u64, timeout_ms: u64) -> ExternalToolsResponse {
        let deadline = Instant::now() + Duration::from_millis(timeout_ms.min(MAX_WAIT_MS));
        let mut inner = self.inner.lock();
        while inner.revision == since_revision {
            let now = Instant::now();
            if now >= deadline {
                break;
            }
            let _ = self.cv.wait_for(&mut inner, deadline - now);
        }
        ExternalToolsResponse {
            revision: inner.revision,
            tools: inner.tools.clone(),
        }
    }
}

fn validate(tool: &ExternalToolDescriptor) -> Result<(), &'static str> {
    if !is_valid_external_tool_name(&tool.name) {
        return Err("name must match ^[a-z0-9_]{1,48}$");
    }
    if tool.description.trim().is_empty() {
        return Err("description is empty");
    }
    let is_object_schema = tool
        .input_schema
        .as_object()
        .is_some_and(|o| o.get("type").and_then(|t| t.as_str()) == Some("object"));
    if !is_object_schema {
        return Err("input schema must be a JSON object with \"type\": \"object\"");
    }
    Ok(())
}

impl ExternalToolRegistry {
    /// Static tool catalog followed by every registered external tool.
    pub fn full_catalog(&self) -> Vec<AiToolDescriptor> {
        build_full_catalog(&self.inner.lock().tools)
    }
}
