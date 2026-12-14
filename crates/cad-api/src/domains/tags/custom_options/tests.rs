use reqwest::Method;
use serde_json::json;
use uuid::Uuid;

use crate::ids::{CustomFieldId, CustomOptionId};

use super::{
    CustomOptionBatch, CustomOptionCreate, CustomOptionReplacement, OPTIONS_BATCH_PATH,
    OPTIONS_PATH, requests,
};

fn option(position: u32) -> CustomOptionCreate {
    CustomOptionCreate::new(
        Some(format!("option {position}")),
        CustomFieldId::from(Uuid::nil()),
        position,
    )
    .expect("valid option input")
}

#[test]
fn request_recipes_define_the_custom_option_http_contract_once() {
    let list = requests::list();
    assert_eq!(list.method, Method::GET);
    assert_eq!(list.path, OPTIONS_PATH);
    assert!(list.query.is_none());
    assert!(list.body.is_none());

    let create_input = option(0);
    let create = requests::create(&create_input);
    assert_eq!(create.method, Method::POST);
    assert_eq!(create.path, OPTIONS_PATH);
    assert!(create.query.is_none());
    assert_eq!(create.body, Some(&create_input));

    let batch = CustomOptionBatch::try_from(vec![option(1)]).expect("valid batch");
    let create_batch = requests::create_batch(&batch);
    assert_eq!(create_batch.method, Method::POST);
    assert_eq!(create_batch.path, OPTIONS_BATCH_PATH);
    assert!(create_batch.query.is_none());
    assert_eq!(create_batch.body, Some(&batch));

    let id = CustomOptionId::from(Uuid::nil());
    let replacement = CustomOptionReplacement::new(
        Some("Updated".to_owned()),
        CustomFieldId::from(Uuid::nil()),
        2,
    )
    .expect("valid custom-option replacement");
    let replace = requests::replace(id, &replacement);
    assert_eq!(replace.method, Method::PUT);
    assert_eq!(replace.path, format!("{OPTIONS_PATH}/{id}"));
    assert!(replace.query.is_none());
    assert_eq!(
        serde_json::to_value(replace.body.expect("replacement body"))
            .expect("serializable replacement"),
        json!({
            "id": Uuid::nil(),
            "value": "Updated",
            "fieldId": Uuid::nil(),
            "position": 2
        })
    );

    let delete = requests::delete(id);
    assert_eq!(delete.method, Method::DELETE);
    assert_eq!(delete.path, format!("{OPTIONS_PATH}/{id}"));
    assert!(delete.query.is_none());
    assert!(delete.body.is_none());
}

#[test]
fn batch_serializes_using_embedded_options_contract() {
    let batch = CustomOptionBatch::try_from(vec![option(0)]).expect("valid batch");

    assert_eq!(
        serde_json::to_value(batch).expect("serializable"),
        json!({
            "options": [{
                "value": "option 0",
                "fieldId": Uuid::nil(),
                "position": 0
            }]
        })
    );
}

#[test]
fn batch_rejects_more_than_fifty_options() {
    let error = CustomOptionBatch::try_from((0..51).map(option).collect::<Vec<_>>())
        .expect_err("oversized batch must fail");

    assert_eq!(error.actual(), 51);
    assert_eq!(error.maximum(), 50);
}

#[test]
fn deserialize_rejects_value_over_backend_limit() {
    let error = serde_json::from_value::<CustomOptionCreate>(json!({
        "value": "x".repeat(1025),
        "fieldId": Uuid::nil(),
        "position": 0
    }))
    .expect_err("oversized value must fail");

    assert!(error.to_string().contains("at most 1024"));
}

#[test]
fn input_rejects_server_managed_and_unknown_fields() {
    assert!(
        serde_json::from_value::<CustomOptionCreate>(
            json!({"id": Uuid::nil(), "fieldId": Uuid::nil(), "position": 0})
        )
        .is_err()
    );
}
