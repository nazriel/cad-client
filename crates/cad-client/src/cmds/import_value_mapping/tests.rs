#[test]
fn schema_describes_value_mapping() {
    let schema = super::schema();
    assert_eq!(schema["resource"], "import-value-mapping");
    assert_eq!(schema["commands"]["update"]["input"]["type"], "array");
}
