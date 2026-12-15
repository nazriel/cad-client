#[test]
fn schema_has_id_free_input_and_server_filter() {
    let schema = super::schema();
    assert_eq!(schema["resource"], "unit");
    assert_eq!(schema["commands"]["list"]["filter"]["applied"], "server");
    assert!(
        schema["commands"]["create"]["input"]["properties"]
            .get("id")
            .is_none()
    );
    assert_eq!(
        schema["commands"]["create"]["input"]["properties"]["sequence"]["minimum"],
        0.0
    );
}
