use super::*;
use serde_json::json;
use uuid::Uuid;
#[test]
fn requests_use_contract_paths_queries_and_consistent_update_id() {
    let id = RiskUnitId::from_uuid(Uuid::from_u128(1));
    let period = ReportingPeriodId::from_uuid(Uuid::from_u128(2));
    let input = RiskUnitInput {
        label: "Site".into(),
        description: String::new(),
        organizational_unit_id: OrganizationalUnitId::from_uuid(Uuid::from_u128(3)),
        location_source: "Brussels".into(),
        revenue_currency_id: UnitId::from_uuid(Uuid::from_u128(4)),
        revenue_value: Some(12.0),
    };
    let update = requests::update(id, &input);
    assert_eq!(update.method, Method::PUT);
    assert_eq!(update.path, format!("/api/risks/v1/risk-units/{id}"));
    let body = serde_json::to_value(update.body).unwrap();
    assert_eq!(body["id"], id.to_string());
    assert_eq!(body["revenueValue"], 12.0);
    let result = requests::results(period, id);
    assert_eq!(result.path, "/api/risks/v1/risk-results");
    assert_eq!(
        result.query.unwrap(),
        vec![
            ("reportingPeriodId_equals".into(), period.to_string()),
            ("riskUnitId_equals".into(), id.to_string())
        ]
    );
    assert_eq!(requests::duplicate(id).method, Method::POST);
    assert!(requests::duplicate(id).body.is_none());
    assert_eq!(serde_json::to_value(HazardType::Gdp).unwrap(), json!("GDP"));
    assert!(
        RiskUnitInput {
            revenue_value: Some(-1.0),
            ..input
        }
        .validate()
        .is_err()
    );
}
