#[test]
fn schema_describes_column_mapping() {
    let schema = super::schema();
    assert_eq!(schema["resource"], "import-column-mapping");
    assert_eq!(schema["commands"]["update"]["mutates"], true);
}
