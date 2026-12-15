#[test]
fn schema_has_request_commands() {
    let s = super::schema();
    assert!(s["commands"]["create"]["input"].is_object());
}
