//! MCP `tools/list`, OpenAI function-calling and OpenAPI 3.1.0 renderings of a tool catalog,
//! plus the merge of external mod tools into the static catalog.

use crate::catalog::ai_tool_registry::{AiToolDescriptor, build_ai_tools_catalog};
use crate::messages::ai_bridge::{
    EXTERNAL_TOOL_PREFIX, ExternalToolDescriptor, external_tool_method,
};
use serde_json::{Map, Value, json};

/// Exposes external mod tools as catalog entries (`ext_<name>` -> `ext.<name>`).
pub fn external_tool_descriptors(external: &[ExternalToolDescriptor]) -> Vec<AiToolDescriptor> {
    external
        .iter()
        .map(|t| AiToolDescriptor {
            name: format!("{EXTERNAL_TOOL_PREFIX}{}", t.name),
            rpc_method: external_tool_method(&t.name),
            description: t.description.clone(),
            input_schema: t.input_schema.clone(),
        })
        .collect()
}

/// Static catalog followed by the given external mod tools.
pub fn build_full_catalog(external: &[ExternalToolDescriptor]) -> Vec<AiToolDescriptor> {
    let mut catalog = build_ai_tools_catalog();
    catalog.extend(external_tool_descriptors(external));
    catalog
}

/// Renders MCP `tools/list` JSON array (`[{"name", "description", "inputSchema"}, ...]`).
pub fn build_mcp_tools_json(catalog: &[AiToolDescriptor]) -> Value {
    let list: Vec<Value> = catalog
        .iter()
        .map(|t| {
            json!({
                "name": t.name,
                "description": t.description,
                "inputSchema": t.input_schema,
            })
        })
        .collect();
    Value::Array(list)
}

/// Renders OpenAI / Ollama / LM Studio / `llama.cpp` function-calling tools payload (`GET /tools/openai.json`).
pub fn build_openai_tools_json(catalog: &[AiToolDescriptor]) -> Value {
    let tools: Vec<Value> = catalog
        .iter()
        .map(|t| {
            json!({
                "type": "function",
                "function": {
                    "name": t.name,
                    "description": t.description,
                    "parameters": t.input_schema,
                }
            })
        })
        .collect();
    json!({ "tools": tools })
}

/// Renders an OpenAPI 3.1.0 specification document (`GET /openapi.json`) exposing every tool
/// as a typed `POST /rpc/{tool_name}` operation plus `/status`, `/rpc`, and `/events/wait`.
pub fn build_openapi_spec_json(catalog: &[AiToolDescriptor], port: u16) -> Value {
    let mut paths = Map::new();

    paths.insert(
        "/status".to_string(),
        json!({
            "get": {
                "operationId": "get_bridge_status",
                "summary": "Check Arma 3 3DEN AI Bridge live status",
                "responses": { "200": { "description": "Bridge status JSON" } }
            }
        }),
    );

    paths.insert(
        "/events/wait".to_string(),
        json!({
            "get": {
                "operationId": "wait_ask_ai_events",
                "summary": "Long-poll for 3DEN 'Ask AI' context menu and Ctrl+Shift+A prompts",
                "parameters": [
                    {
                        "name": "after",
                        "in": "query",
                        "required": false,
                        "schema": { "type": "integer", "minimum": 0, "default": 0 }
                    },
                    {
                        "name": "timeout_ms",
                        "in": "query",
                        "required": false,
                        "schema": { "type": "integer", "minimum": 0, "maximum": 30000, "default": 15000 }
                    }
                ],
                "responses": { "200": { "description": "Sequenced Ask AI events" } }
            }
        }),
    );

    for t in catalog {
        let route = format!("/rpc/{}", t.name);
        paths.insert(
            route,
            json!({
                "post": {
                    "operationId": t.name,
                    "summary": t.description,
                    "x-rpc-method": t.rpc_method,
                    "requestBody": {
                        "required": true,
                        "content": { "application/json": { "schema": t.input_schema } }
                    },
                    "responses": { "200": { "description": "Structured ResponseEnvelope JSON" } }
                }
            }),
        );
    }

    json!({
        "openapi": "3.1.0",
        "info": {
            "title": "TBD 3den Tools — Universal Arma 3 AI Bridge & Tactical Planning API",
            "version": env!("CARGO_PKG_VERSION"),
            "description": "Map-agnostic and modset-agnostic Arma 3 Eden Editor (3DEN) tactical planning, 3D LOS/viewshed/overwatch, CfgVehicles Meijster EDT + Lazy Theta* mobility, Sweet Markers briefing, ACP agent sessions, and CSO-aware scene editing API."
        },
        "servers": [{ "url": format!("http://127.0.0.1:{port}") }],
        "paths": Value::Object(paths)
    })
}
