#[test]
fn schema_has_report_commands_and_language_values() {
    let schema = super::schema();
    assert_eq!(schema["resource"], "report");
    assert!(
        schema["commands"]["update"]["input"]["properties"]
            .get("id")
            .is_none()
    );
    assert_eq!(schema["commands"]["delete"]["confirmationRequired"], true);
    let languages = schema["$defs"]["ReportLanguage"]["oneOf"]
        .as_array()
        .unwrap();
    assert!(languages.iter().any(|entry| entry["const"] == "EN_GB"));
    assert!(languages.iter().any(|entry| entry["const"] == "EN_US"));
}
