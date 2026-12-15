#[test]
fn schema_describes_group_collection() {
    let schema = super::schema();
    assert_eq!(schema["resource"], "status-group");
    assert_eq!(schema["commands"]["list"]["mutates"], false);
    assert_eq!(schema["commands"]["list"]["output"]["type"], "array");
    assert!(schema["$defs"]["StatusGroup"]["properties"]["statusSetId"].is_object());
}
