use crate::catalog::{
    build_ai_tools_catalog, build_openai_tools_json, build_openapi_spec_json,
    resolve_tool_or_method,
};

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

    let openai = build_openai_tools_json();
    assert_eq!(openai["tools"].as_array().unwrap().len(), catalog.len());

    let openapi = build_openapi_spec_json(19833);
    assert_eq!(openapi["openapi"], "3.1.0");
    assert!(openapi["paths"]["/rpc/terrain_check_los"]["post"].is_object());
    assert!(openapi["paths"]["/rpc/agents_list_sessions"]["post"].is_object());
}
