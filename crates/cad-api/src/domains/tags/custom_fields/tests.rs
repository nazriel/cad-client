use reqwest::Method;
use serde_json::json;
use uuid::Uuid;

use super::{CustomFieldCreate, CustomFieldReplacement, FIELDS_PATH, requests};

#[test]
fn request_recipes_define_the_custom_field_http_contract_once() {
    let list = requests::list();
    assert_eq!(list.method, Method::GET);
    assert_eq!(list.path, FIELDS_PATH);
    assert!(list.query.is_none());
    assert!(list.body.is_none());

    let create_input =
        CustomFieldCreate::new(Some("Region".to_owned()), 2).expect("valid custom-field input");
    let create = requests::create(&create_input);
    assert_eq!(create.method, Method::POST);
    assert_eq!(create.path, FIELDS_PATH);
    assert!(create.query.is_none());
    assert_eq!(create.body, Some(&create_input));

    let id = crate::ids::CustomFieldId::from(Uuid::nil());
    let replacement = CustomFieldReplacement::new(Some("Market".to_owned()), 3)
        .expect("valid custom-field replacement");
    let replace = requests::replace(id, &replacement);
    assert_eq!(replace.method, Method::PUT);
    assert_eq!(replace.path, format!("{FIELDS_PATH}/{id}"));
    assert!(replace.query.is_none());
    assert_eq!(
        serde_json::to_value(replace.body.expect("replacement body"))
            .expect("serializable replacement"),
        json!({"id": Uuid::nil(), "name": "Market", "position": 3})
    );

    let delete = requests::delete(id);
    assert_eq!(delete.method, Method::DELETE);
    assert_eq!(delete.path, format!("{FIELDS_PATH}/{id}"));
    assert!(delete.query.is_none());
    assert!(delete.body.is_none());
}

#[test]
fn create_uses_position_wire_name() {
    let input = CustomFieldCreate::new(None, 3).expect("valid field input");

    assert_eq!(
        serde_json::to_value(input).expect("serializable"),
        json!({"name": null, "position": 3})
    );
}

#[test]
fn deserialize_rejects_name_over_backend_limit() {
    let error = serde_json::from_value::<CustomFieldCreate>(json!({
        "name": "x".repeat(129),
        "position": 0
    }))
    .expect_err("oversized name must fail");

    assert!(error.to_string().contains("at most 128"));
}

#[test]
fn input_rejects_server_managed_and_unknown_fields() {
    assert!(
        serde_json::from_value::<CustomFieldCreate>(json!({"id": Uuid::nil(), "position": 0}))
            .is_err()
    );
}
