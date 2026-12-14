#[test]
fn schema_has_create_and_update() {
    let s = super::schema();
    assert!(s["commands"]["create"]["input"].is_object());
    assert!(s["commands"]["update"]["input"].is_object());
}
