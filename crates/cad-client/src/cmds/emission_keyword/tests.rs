#[test]
fn schema_has_list_output() {
    let s = super::schema();
    assert!(s["commands"]["list"]["output"].is_object());
}
