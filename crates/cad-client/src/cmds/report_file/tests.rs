#[test]
fn schema_has_list_command() {
    let schema = super::schema();
    assert_eq!(schema["commands"]["list"]["mutates"], false);
}
