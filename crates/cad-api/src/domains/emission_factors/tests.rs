use super::*;
#[test]
fn requests_use_v2_and_filters() {
    let id: ActivityCategoryId = "7428a57b-ec02-4cf4-90fe-b8d4df7a234e".parse().unwrap();
    let k = keywords_request(id);
    assert_eq!(k.method, Method::GET);
    assert_eq!(k.path, "/api/emission-factors/v2/keywords");
    let a = attributes_request(id, Some("Flights - long-haul"), None);
    assert_eq!(a.method, Method::GET);
    assert_eq!(a.path, "/api/emission-factors/v2/attributes");
    assert_eq!(
        a.query.unwrap()[1],
        ("keyword_equals".into(), "Flights - long-haul".into())
    );
}
#[test]
fn keyword_deserializes_wire_values() {
    let k: Keyword = serde_json::from_str(r#"{"activityTraitType":"TRANSPORT_NO_OPS","datasetVersionId":"f99df8c2-81e5-4d6b-8f24-e0d557ebf4d2","keyword":"Flights"}"#).unwrap();
    assert_eq!(k.activity_trait_type, ActivityTraitType::TransportNoOps);
}
#[test]
fn factor_page_uses_dataset_version_and_pagination() {
    let version: DatasetVersionId = "f99df8c2-81e5-4d6b-8f24-e0d557ebf4d2".parse().unwrap();
    let r = factors_request(version, 2, 250);
    assert_eq!(r.method, Method::GET);
    assert_eq!(
        r.path,
        format!("/api/emission-factors/v2/dataset-versions/{version}/emission-factors")
    );
    assert_eq!(
        r.query.unwrap(),
        [("page".into(), "2".into()), ("limit".into(), "250".into())]
    );
}
