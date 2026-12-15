#[test]
fn schema_describes_ai_extraction() {
    let schema = super::schema();
    assert_eq!(schema["resource"], "import-ai");
    assert_eq!(schema["commands"]["initialize"]["mutates"], true);
}
