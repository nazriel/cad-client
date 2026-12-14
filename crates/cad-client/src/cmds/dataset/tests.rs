#[test]
fn schema_has_list_output() {
    assert!(super::schema()["commands"]["list"]["output"].is_object());
}
