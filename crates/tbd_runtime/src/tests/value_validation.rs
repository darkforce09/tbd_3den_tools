use crate::systems::value_validation::{ValueRule, validate_value, values_equal};
use serde_json::json;
use tbd_protocol::messages::attributes::AttributeKind;
use tbd_protocol::messages::settings::{SettingKind, SettingOption};

fn options() -> Vec<SettingOption> {
    vec![
        SettingOption {
            value: json!(0),
            label: "Low".to_string(),
        },
        SettingOption {
            value: json!(1),
            label: "High".to_string(),
        },
    ]
}

#[test]
fn list_accepts_option_value_or_exact_label_and_rejects_others() {
    let opts = options();
    let rule = ValueRule::for_setting(SettingKind::List, &opts, None, None);
    assert_eq!(validate_value(&rule, &json!(1)), Ok(json!(1)));
    assert_eq!(validate_value(&rule, &json!(1.0)), Ok(json!(1)));
    assert_eq!(validate_value(&rule, &json!("Low")), Ok(json!(0)));
    assert!(validate_value(&rule, &json!(2)).is_err());
    assert!(validate_value(&rule, &json!("low")).is_err());
}

#[test]
fn list_without_known_options_accepts_any_value() {
    let rule = ValueRule::for_setting(SettingKind::List, &[], None, None);
    assert_eq!(validate_value(&rule, &json!("x")), Ok(json!("x")));
    let rule = ValueRule::for_attribute(AttributeKind::List, &[], None, None);
    assert_eq!(validate_value(&rule, &json!(7)), Ok(json!(7)));
}

#[test]
fn numbers_are_bounded_inclusively() {
    let rule = ValueRule::for_setting(SettingKind::Slider, &[], Some(0.0), Some(10.0));
    assert_eq!(validate_value(&rule, &json!(0)), Ok(json!(0.0)));
    assert_eq!(validate_value(&rule, &json!(10)), Ok(json!(10.0)));
    assert!(validate_value(&rule, &json!(-0.5)).is_err());
    assert!(validate_value(&rule, &json!(10.5)).is_err());
    assert!(validate_value(&rule, &json!("5")).is_err());
}

#[test]
fn checkbox_accepts_booleans_and_zero_one() {
    let rule = ValueRule::for_attribute(AttributeKind::Checkbox, &[], None, None);
    assert_eq!(validate_value(&rule, &json!(true)), Ok(json!(true)));
    assert_eq!(validate_value(&rule, &json!(0)), Ok(json!(false)));
    assert!(validate_value(&rule, &json!(2)).is_err());
    assert!(validate_value(&rule, &json!("true")).is_err());
}

#[test]
fn color_needs_three_or_four_unit_components() {
    let rule = ValueRule::for_setting(SettingKind::Color, &[], None, None);
    assert!(validate_value(&rule, &json!([1, 0.5, 0])).is_ok());
    assert!(validate_value(&rule, &json!([1, 0.5, 0, 1])).is_ok());
    assert!(validate_value(&rule, &json!([1, 0.5])).is_err());
    assert!(validate_value(&rule, &json!([1, 2, 0])).is_err());
}

#[test]
fn text_accepts_strings_numbers_and_arrays_only() {
    let rule = ValueRule::for_attribute(AttributeKind::Edit, &[], None, None);
    assert!(validate_value(&rule, &json!("hint 'x'")).is_ok());
    assert!(validate_value(&rule, &json!(3)).is_ok());
    assert!(validate_value(&rule, &json!([1, 2, 0])).is_ok());
    assert!(validate_value(&rule, &json!(true)).is_err());
}

#[test]
fn integer_and_float_encodings_compare_equal() {
    assert!(values_equal(&json!(1), &json!(1.0)));
    assert!(!values_equal(&json!(1), &json!(1.1)));
    assert!(values_equal(&json!("a"), &json!("a")));
}
