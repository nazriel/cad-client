#[test]
fn schema_has_cursor_page_and_limit() {
    let schema = super::schema();
    assert_eq!(schema["resource"], "inventory-export");
    assert_eq!(
        schema["commands"]["list"]["input"]["properties"]["limit"]["maximum"],
        250
    );
}
