#[test]
fn schema_has_commands_and_id_free_input() {
    let schema = super::schema();
    assert_eq!(schema["resource"], "simulation-manipulation");
    assert_eq!(schema["commands"]["set-status"]["mutates"], true);
    assert!(
        schema["commands"]["create"]["input"]["properties"]
            .get("id")
            .is_none()
    );
}
