#[test]
fn schema_has_id_free_write_inputs() {
    let schema = super::schema();
    assert_eq!(schema["resource"], "business-metric-value");
    assert!(
        schema["commands"]["create"]["input"]["properties"]
            .get("id")
            .is_none()
    );
}
