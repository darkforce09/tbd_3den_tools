//! Loopback HTTP/1.1 client forwarding requests to `127.0.0.1:<port>`.

pub(crate) mod loopback_http_client;

pub(crate) use loopback_http_client::{
    discover_loopback_instances, fetch_tool_catalog, loopback_get_json, loopback_rpc,
    wait_external_tools_changed,
};
