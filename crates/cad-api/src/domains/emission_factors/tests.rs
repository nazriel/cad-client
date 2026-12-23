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
#[test]
fn factor_read_requests_use_v2_paths() {
    let id: crate::ids::EmissionFactorId = "c4feaf00-c01c-4ce3-8bf1-6456748c7078".parse().unwrap();
    let version: DatasetVersionId = "f99df8c2-81e5-4d6b-8f24-e0d557ebf4d2".parse().unwrap();
    let get = factor_request(id);
    assert_eq!(get.method, Method::GET);
    assert_eq!(
        get.path,
        format!("/api/emission-factors/v2/emission-factors/{id}")
    );
    assert_eq!(
        factor_values_request(id, None).path,
        format!("/api/emission-factors/v2/emission-factors/{id}/emission-factor-values")
    );
    assert_eq!(
        factor_values_request(id, Some(version)).path,
        format!(
            "/api/emission-factors/v2/dataset-versions/{version}/emission-factors/{id}/emission-factor-values"
        )
    );
}
#[test]
fn factor_unit_filters_use_wire_query_names() {
    let id: ActivityCategoryId = "7428a57b-ec02-4cf4-90fe-b8d4df7a234e".parse().unwrap();
    let r = units_request(id, Some("Flights"), Some("Economy"), None);
    assert_eq!(r.path, "/api/emission-factors/v2/units");
    assert_eq!(
        r.query.unwrap()[1],
        ("keyword_equals".into(), "Flights".into())
    );
}
#[test]
fn similarity_search_uses_v1_wire_parameters() {
    let version: DatasetVersionId = "0083c8b5-eb47-4565-993d-cf596d1ab961".parse().unwrap();
    let request = similarity_request(version, "banana", 1, 25);
    assert_eq!(request.method, Method::GET);
    assert_eq!(request.path, "/api/emission-factors/v1/emission-factors");
    assert_eq!(
        request.query.unwrap(),
        [
            ("embedding_vectorSimilarity".into(), "banana".into()),
            ("page".into(), "1".into()),
            ("limit".into(), "25".into()),
            ("order".into(), "similarity_desc".into()),
            ("datasetVersionId_equals".into(), version.to_string())
        ]
    );
}
#[test]
fn connected_similarity_search_uses_v2_wire_parameters() {
    let r = connected_factors_request(1, 25, Some("similarity_desc"), Some("banana"));
    assert_eq!(r.method, Method::GET);
    assert_eq!(r.path, "/api/emission-factors/v2/emission-factors");
    assert_eq!(
        r.query.unwrap(),
        [
            ("page".into(), "1".into()),
            ("limit".into(), "25".into()),
            ("order".into(), "similarity_desc".into()),
            ("embedding_vectorSimilarity".into(), "banana".into())
        ]
    );
}

#[test]
fn publisher_and_publication_requests_preserve_filter_and_paths() {
    let request = super::publishers_request();
    assert_eq!(request.method, reqwest::Method::GET);
    assert_eq!(request.path, "/api/emission-factors/v1/publishers");
    assert!(request.query.is_none());
    let version = crate::ids::DatasetVersionId::from(uuid::Uuid::nil());
    let request = super::publications_request(Some(version));
    assert_eq!(request.method, reqwest::Method::GET);
    assert_eq!(request.path, "/api/emission-factors/v1/publications");
    assert_eq!(
        request.query.unwrap(),
        vec![("datasetVersionId_equals".to_owned(), version.to_string())]
    );
    assert!(super::publications_request(None).query.is_none());
}

#[test]
fn publication_reads_nullable_dates_and_publisher_id() {
    let value = serde_json::json!({"id": uuid::Uuid::nil(), "name":"Study", "url":null, "publishedOn":"2024-01-31", "publisherId":uuid::Uuid::nil()});
    let publication: super::Publication = serde_json::from_value(value.clone()).unwrap();
    assert_eq!(serde_json::to_value(publication).unwrap(), value);
    let schema = serde_json::to_value(schemars::schema_for!(super::Publication)).unwrap();
    assert_eq!(schema["properties"]["publishedOn"]["format"], "date");
}
