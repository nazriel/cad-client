#[test]
fn schema_has_patch_and_replace() {
    let s = super::schema();
    assert!(s["commands"]["patch"]["input"].is_object());
    assert!(s["commands"]["replace"]["input"].is_object());
}
