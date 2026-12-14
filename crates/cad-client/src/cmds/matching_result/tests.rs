#[test]
fn schema_has_result_commands() {
    let s = super::schema();
    assert!(s["commands"]["patch"]["input"].is_object());
}
