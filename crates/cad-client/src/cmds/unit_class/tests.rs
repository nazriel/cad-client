#[test]
fn schema_describes_unit_class_collection() {
    let schema = super::schema();
    assert_eq!(schema["resource"], "unit-class");
    assert_eq!(schema["commands"]["list"]["output"]["type"], "array");
    assert!(schema["$defs"]["UnitClassSlug"]["enum"].is_array());
}
