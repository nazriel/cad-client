use super::{
    BusinessMetricInput, BusinessMetricValueInput, DateGranularity, MetricValueStatus, UpdateWire,
    validate_text,
};
use crate::ids::BusinessMetricValueId;
use serde_json::json;
use uuid::Uuid;

#[test]
fn inputs_match_contract_and_reject_server_ids() {
    let input = json!({"startDate":"2026-01-01","endDate":"2026-12-31","showAsRange":true,"dateGranularity":"YEAR","businessMetricId":null,"reportingPeriodId":Uuid::nil(),"organizationalUnitId":Uuid::nil(),"value":42.0,"description":"Total"});
    let value: BusinessMetricValueInput = serde_json::from_value(input.clone()).unwrap();
    assert_eq!(value.date_granularity, DateGranularity::Year);
    let id = BusinessMetricValueId::from(Uuid::nil());
    let mut expected = input.clone();
    expected["id"] = json!(id);
    assert_eq!(
        serde_json::to_value(UpdateWire { id, input: &value }).unwrap(),
        expected
    );
    assert!(serde_json::from_value::<BusinessMetricValueInput>(expected).is_err());
    assert!(
        serde_json::from_value::<BusinessMetricInput>(
            json!({"id":id,"name":"Sales","unitId":null})
        )
        .is_err()
    );
    assert!(validate_text(&"x".repeat(129), "name").is_err());
    assert_eq!(
        serde_json::to_value(MetricValueStatus::Active).unwrap(),
        "ACTIVE"
    );
}
