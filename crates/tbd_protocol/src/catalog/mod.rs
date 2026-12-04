//! JSON Schema export and universal MCP / OpenAI / OpenAPI 3.1.0 tool catalogs.

pub mod ai_tool_registry;
pub mod json_schema_export;
pub mod screen_schema_catalog;
pub mod screen_tool_registry;
pub mod tool_renderers;

pub use ai_tool_registry::{
    AiToolDescriptor, EmptyToolParams, build_ai_tools_catalog, resolve_tool_or_method,
};
pub use json_schema_export::{
    IpcProtocolSchemaCatalog, generate_ai_tools_schema_json, generate_protocol_schema_json,
};
pub use tool_renderers::{
    build_full_catalog, build_mcp_tools_json, build_openai_tools_json, build_openapi_spec_json,
    external_tool_descriptors,
};
