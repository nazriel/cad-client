#[test]
fn schema_describes_option_commands() {
    let schema = super::schema();
    assert_eq!(schema["resource"], "custom-option");
    assert_eq!(schema["commands"]["create-batch"]["input"]["maxItems"], 50);
    assert_eq!(schema["commands"]["list"]["filter"]["applied"], "locally");
    let input = &schema["$defs"]["CustomOptionInput"];
    assert!(input["properties"].get("id").is_none());
    assert_eq!(input["additionalProperties"], false);
    assert_eq!(input["properties"]["value"]["maxLength"], 1024);
}
