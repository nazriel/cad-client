#[test]
fn schema_describes_sheet_commands() {
    let schema = super::schema();
    assert_eq!(schema["resource"], "import-sheet-mapping");
    assert_eq!(schema["commands"]["activate"]["mutates"], true);
}
