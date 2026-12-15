#[test]
fn schema_describes_uncertainty_collection() {
    let schema = super::schema();
    assert_eq!(schema["resource"], "uncertainty");
    assert_eq!(schema["commands"]["list"]["output"]["type"], "array");
    assert!(schema["$defs"]["ModelType"]["enum"].is_array());
}
