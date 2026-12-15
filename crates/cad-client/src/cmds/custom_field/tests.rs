#[test]
fn schema_describes_field_commands() {
    let schema = super::schema();
    assert_eq!(schema["resource"], "custom-field");
    assert_eq!(schema["commands"]["list"]["output"]["type"], "array");
    assert_eq!(schema["commands"]["delete"]["confirmation"], true);
    let input = &schema["$defs"]["CustomFieldInput"];
    assert!(input["properties"].get("id").is_none());
    assert_eq!(input["additionalProperties"], false);
    assert_eq!(input["properties"]["name"]["maxLength"], 128);
}
