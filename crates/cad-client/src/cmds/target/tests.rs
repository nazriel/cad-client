use super::schema;
use serde_json::json;

#[test]
fn schema_describes_commands_and_id_free_input() {
    let schema = schema();
    assert_eq!(schema["resource"], "target");
    assert_eq!(schema["commands"]["list"]["mutates"], false);
    assert!(
        schema["commands"]["update"]["input"]["properties"]
            .get("id")
            .is_none()
    );
    assert_eq!(schema["commands"]["update"]["idArgument"], "<target-id>");
    let values: Vec<_> = schema["$defs"]["TargetMetric"]["oneOf"]
        .as_array()
        .unwrap()
        .iter()
        .map(|value| value["const"].clone())
        .collect();
    assert_eq!(
        serde_json::Value::Array(values),
        json!([
            "PERCENT_REDUCTION_PER_YEAR",
            "PERCENT_REDUCTION_BY_TARGET_YEAR",
            "TCO2E_IN_TARGET_YEAR",
            "TCO2E_REDUCTION_PER_YEAR",
            "TCO2E_REDUCTION_BY_TARGET_YEAR"
        ])
    );
}
