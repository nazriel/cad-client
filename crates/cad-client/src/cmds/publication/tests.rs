#[test]
fn schema_describes_the_publication_list() {
    let schema = super::schema();
    assert_eq!(schema["resource"], "publication");
    assert_eq!(schema["commands"]["list"]["mutates"], false);
}
