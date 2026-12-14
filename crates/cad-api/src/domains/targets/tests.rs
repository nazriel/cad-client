use super::{
    CompanySize, TargetId, TargetInput, TargetMetric, TargetSetId, TargetSetInput, requests,
};
use reqwest::Method;
use serde_json::json;
use uuid::Uuid;

#[test]
fn recipes_follow_current_contract_and_duplicate_ids_only_on_wire() {
    let id = TargetSetId::from(Uuid::from_u128(1));
    let target_id = TargetId::from(Uuid::from_u128(2));
    let sets = requests::sets();
    assert_eq!(sets.method, Method::GET);
    assert_eq!(sets.path, "/api/targets/v2/target-sets");
    let create = requests::create_set();
    assert_eq!(create.method, Method::POST);
    assert_eq!(create.path, "/api/targets/v1/target-sets");
    assert!(create.body.is_none());
    assert_eq!(
        requests::list(id).path,
        format!("/api/targets/v1/target-sets/{id}/targets")
    );
    assert_eq!(
        requests::year_range(id).path,
        format!("/api/targets/v1/target-sets/{id}/target-year-range")
    );
    let input = TargetSetInput {
        company_size: Some(CompanySize::Sme),
        target_type: None,
        target_term: None,
        reporting_period_id: None,
        target_year: None,
        position: 0,
    };
    let update = requests::update_set(id, &input);
    assert_eq!(update.method, Method::PUT);
    assert_eq!(update.path, format!("/api/targets/v1/target-sets/{id}"));
    assert_eq!(
        serde_json::to_value(update.body.unwrap()).unwrap(),
        json!({"id":id,"companySize":"SME","targetType":null,"targetTerm":null,"reportingPeriodId":null,"targetYear":null,"position":0})
    );
    let input = TargetInput {
        target_metric: Some(TargetMetric::PercentReductionPerYear),
        target_value: Some(3.0),
    };
    let update = requests::update(target_id, &input);
    assert_eq!(update.method, Method::PUT);
    assert_eq!(update.path, format!("/api/targets/v1/target/{target_id}"));
    assert_eq!(
        serde_json::to_value(update.body.unwrap()).unwrap(),
        json!({"id":target_id,"targetMetric":"PERCENT_REDUCTION_PER_YEAR","targetValue":3.0})
    );
}

#[test]
fn input_rejects_ids_unknown_fields_and_invalid_enums() {
    assert!(
        serde_json::from_value::<TargetSetInput>(json!({"position":0,"id":Uuid::nil()})).is_err()
    );
    assert!(
        serde_json::from_value::<TargetSetInput>(json!({"position":0,"targetType":"OTHER"}))
            .is_err()
    );
    assert!(serde_json::from_value::<TargetInput>(json!({"id":Uuid::nil()})).is_err());
    assert!(serde_json::from_value::<TargetInput>(json!({"targetMetric":"OTHER"})).is_err());
}
