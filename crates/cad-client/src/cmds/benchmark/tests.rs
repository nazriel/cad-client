use super::schema;

#[test]
fn schema_describes_the_id_free_cli_contract() {
    let schema = schema();

    assert_eq!(schema["resource"], "benchmark");
    assert_eq!(schema["cardinality"], "singleton");
    assert_eq!(schema["serverManagedFields"], serde_json::json!(["id"]));
    let input = &schema["commands"]["update"]["input"];
    assert!(input["properties"].get("id").is_none());
    assert!(
        !input["required"]
            .as_array()
            .expect("required fields")
            .contains(&serde_json::json!("id"))
    );
    assert_eq!(
        schema["commands"]["update"]["inputTransport"]["argument"],
        "--input"
    );
    assert_eq!(schema["$defs"]["Location"]["enum"][0], "WORLD");
    assert_eq!(
        input["properties"]["location"]["anyOf"][0]["$ref"],
        "#/$defs/Location"
    );
    assert!(
        schema["commands"]["read"]["output"]["properties"]
            .get("id")
            .is_some()
    );
}
