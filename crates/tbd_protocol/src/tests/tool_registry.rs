use crate::catalog::{
    build_ai_tools_catalog, build_full_catalog, build_mcp_tools_json, build_openai_tools_json,
    build_openapi_spec_json, resolve_tool_or_method,
};
use crate::messages::ai_bridge::{ExternalToolDescriptor, is_valid_external_tool_name};
use serde_json::json;

#[test]
fn resolves_underscored_tool_names_and_dotted_methods() {
    assert_eq!(
        resolve_tool_or_method("terrain_map_digest"),
        "terrain.map_digest"
    );
    assert_eq!(
        resolve_tool_or_method("ai_bridge_wait_events"),
        "ai_bridge.wait_events"
    );
    assert_eq!(
        resolve_tool_or_method("agents_list_sessions"),
        "agents.list_sessions"
    );
    assert_eq!(resolve_tool_or_method("menu_get_state"), "menu.get_state");
    assert_eq!(resolve_tool_or_method("settings_set"), "settings.set");
    assert_eq!(resolve_tool_or_method("attributes_list"), "attributes.list");
    assert_eq!(
        resolve_tool_or_method("mobility.solve_route"),
        "mobility.solve_route"
    );
}

#[test]
fn every_tool_has_valid_function_name_and_inlined_object_schema() {
    let catalog = build_ai_tools_catalog();
    assert!(catalog.len() >= 35);
    for item in &catalog {
        assert!(
            item.name
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_'),
            "invalid function name: {}",
            item.name
        );
        assert_eq!(resolve_tool_or_method(&item.name), item.rpc_method);
        assert_eq!(item.input_schema["type"], "object");
        let dumped = serde_json::to_string(&item.input_schema).unwrap();
        assert!(
            !dumped.contains("\"$ref\""),
            "schema for {} still contains unresolved $ref",
            item.name
        );
    }

    let openai = build_openai_tools_json(&catalog);
    assert_eq!(openai["tools"].as_array().unwrap().len(), catalog.len());

    let openapi = build_openapi_spec_json(&catalog, 19833);
    assert_eq!(openapi["openapi"], "3.1.0");
    assert!(openapi["paths"]["/rpc/terrain_check_los"]["post"].is_object());
    assert!(openapi["paths"]["/rpc/agents_list_sessions"]["post"].is_object());
}

#[test]
fn external_tools_merge_into_every_catalog_rendering() {
    let external = vec![ExternalToolDescriptor {
        name: "ofcra_spawn_ied".to_string(),
        description: "Spawn an IED".to_string(),
        input_schema: json!({"type": "object", "properties": {"pos": {"type": "array"}}}),
        timeout_s: 10,
        source: "runtime".to_string(),
    }];
    let static_len = build_ai_tools_catalog().len();
    let catalog = build_full_catalog(&external);
    assert_eq!(catalog.len(), static_len + 1);

    let ext = catalog.last().unwrap();
    assert_eq!(ext.name, "ext_ofcra_spawn_ied");
    assert_eq!(ext.rpc_method, "ext.ofcra_spawn_ied");
    assert_eq!(resolve_tool_or_method(&ext.name), ext.rpc_method);

    let mcp = build_mcp_tools_json(&catalog);
    assert_eq!(mcp.as_array().unwrap().len(), catalog.len());
    assert_eq!(
        mcp.as_array().unwrap().last().unwrap()["name"],
        "ext_ofcra_spawn_ied"
    );
    let openai = build_openai_tools_json(&catalog);
    assert_eq!(openai["tools"].as_array().unwrap().len(), catalog.len());
    let openapi = build_openapi_spec_json(&catalog, 19833);
    assert_eq!(
        openapi["paths"]["/rpc/ext_ofcra_spawn_ied"]["post"]["x-rpc-method"],
        "ext.ofcra_spawn_ied"
    );
}

#[test]
fn external_tool_names_are_lowercase_identifiers_within_length() {
    assert!(is_valid_external_tool_name("ofcra_spawn_ied"));
    assert!(is_valid_external_tool_name(&"a".repeat(48)));
    assert!(!is_valid_external_tool_name(&"a".repeat(49)));
    assert!(!is_valid_external_tool_name(""));
    assert!(!is_valid_external_tool_name("Spawn"));
    assert!(!is_valid_external_tool_name("spawn-ied"));
    assert!(!is_valid_external_tool_name("spawn.ied"));
}
