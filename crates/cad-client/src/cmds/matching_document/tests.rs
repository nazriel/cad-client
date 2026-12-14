#[test]
fn schema_has_preview() {
    assert!(super::schema()["commands"]["preview"]["output"].is_object());
}
