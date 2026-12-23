#[test]
fn schema_describes_the_publisher_list() {
    let schema = super::schema();
    assert_eq!(schema["resource"], "publisher");
    assert_eq!(schema["commands"]["list"]["mutates"], false);
}
