#[test]
fn schema_describes_set_collection() {
    let schema = super::schema();
    assert_eq!(schema["resource"], "status-set");
    assert_eq!(schema["commands"]["list"]["mutates"], false);
    assert_eq!(schema["commands"]["list"]["output"]["type"], "array");
    assert!(schema["$defs"]["StatusSet"]["properties"]["reportingPeriodId"].is_object());
}
