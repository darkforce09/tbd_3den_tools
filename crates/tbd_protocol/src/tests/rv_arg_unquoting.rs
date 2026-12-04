use crate::wire::unquote_rv_arg;

#[test]
fn unquotes_escaped_json_argument_from_arma() {
    let arma_arg = r#"{""path"":""FOB/Alpha"",""data"":""[\""TBD_V2\""]""}"#;
    let quoted = format!("\"{arma_arg}\"");
    let unquoted = unquote_rv_arg(&quoted);
    let value: serde_json::Value =
        serde_json::from_str(&unquoted).expect("unquoted string must be valid JSON");
    assert_eq!(value["path"], "FOB/Alpha");
    assert_eq!(value["data"], "[\"TBD_V2\"]");
}

#[test]
fn handles_empty_and_unquoted_inputs() {
    assert_eq!(unquote_rv_arg("\"\""), "");
    assert_eq!(unquote_rv_arg(""), "");
    assert_eq!(unquote_rv_arg(r#"{"ok":true}"#), r#"{"ok":true}"#);
    assert_eq!(unquote_rv_arg("42"), "42");
}
