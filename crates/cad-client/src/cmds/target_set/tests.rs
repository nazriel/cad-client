use super::schema;

#[test]
fn schema_describes_singleton_commands_and_id_free_input() {
    let schema = schema();
    assert_eq!(schema["resource"], "target-set");
    assert_eq!(schema["cardinality"], "singleton");
    assert_eq!(schema["commands"]["create"]["mutates"], true);
    assert_eq!(schema["commands"]["year-range"]["mutates"], false);
    assert!(
        schema["commands"]["update"]["input"]["properties"]
            .get("id")
            .is_none()
    );
}
