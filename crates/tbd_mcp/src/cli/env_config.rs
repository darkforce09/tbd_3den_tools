//! Centralized environment variable lookup for `tbd_mcp`.

use tbd_protocol::messages::ai_bridge::DEFAULT_BRIDGE_PORT;

/// Reads default loopback bridge port from `TBD_AI_BRIDGE_PORT` or `TBD_AI_BRIDGE_URL`.
pub(crate) fn default_bridge_port() -> u16 {
    let mut port = std::env::var("TBD_AI_BRIDGE_PORT")
        .ok()
        .and_then(|s| s.parse::<u16>().ok())
        .unwrap_or(DEFAULT_BRIDGE_PORT);

    if let Ok(url) = std::env::var("TBD_AI_BRIDGE_URL")
        && let Some(p) = extract_port_from_url(&url)
    {
        port = p;
    }

    port
}

/// Extracts the TCP port from an `http://127.0.0.1:<port>/...` or `localhost:<port>` string.
pub(crate) fn extract_port_from_url(url: &str) -> Option<u16> {
    let rest = url
        .trim()
        .strip_prefix("http://")
        .or_else(|| url.trim().strip_prefix("https://"))
        .unwrap_or(url.trim());
    let auth = rest.split('/').next()?;
    let (_, port_s) = auth.split_once(':')?;
    port_s.parse::<u16>().ok()
}
