use super::{ImportCreate, ImportUpdate, requests};
use crate::ids::ImportId;
use reqwest::Method;
use serde_json::json;
use uuid::Uuid;
#[test]
fn patch_preserves_omission_and_explicit_null() {
    let input: ImportUpdate =
        serde_json::from_value(json!({"context":null,"activityCategoryIds":[]})).unwrap();
    assert_eq!(
        serde_json::to_value(input).unwrap(),
        json!({"context":null,"activityCategoryIds":[]})
    );
    let empty: ImportUpdate = serde_json::from_value(json!({})).unwrap();
    assert_eq!(serde_json::to_value(empty).unwrap(), json!({}));
    assert!(serde_json::from_value::<ImportUpdate>(json!({"unknown":1})).is_err());
}
#[test]
fn requests_use_v2_and_api_filters() {
    let id = ImportId::from(Uuid::nil());
    let input: ImportCreate =
        serde_json::from_value(json!({"factorMapping":"AI_DOCUMENT_SCREENING"})).unwrap();
    assert_eq!(
        requests::list(2, 100, Some("createdAt")).query,
        Some(vec![
            ("page".into(), "2".into()),
            ("limit".into(), "100".into()),
            ("order".into(), "createdAt".into())
        ])
    );
    assert_eq!(
        requests::get(id).path,
        format!("/api/imports/v2/imports/{id}")
    );
    assert_eq!(
        requests::status(id).path,
        format!("/api/imports/v2/imports/{id}/status")
    );
    assert_eq!(requests::create(&input).method, Method::POST);
    let patch: ImportUpdate = serde_json::from_value(json!({"context":null})).unwrap();
    assert_eq!(requests::update(id, &patch).method, Method::PATCH);
}

#[test]
fn value_mapping_preserves_nullable_and_fingerprint_values() {
    let id = Uuid::nil();
    let value = json!({"id":id,"type":"EMISSION_FACTOR_FINGERPRINT","keys":["source",null],"values":[{"emissionFactorId":id,"datasetId":id,"datasetVersionId":id},null],"source":"AI"});
    let mapping: super::ValueMapping = serde_json::from_value(value.clone()).unwrap();
    assert_eq!(serde_json::to_value(mapping).unwrap(), value);
}
