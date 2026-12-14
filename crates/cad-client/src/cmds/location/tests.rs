#[test]
fn schema_describes_lookup() {
    let schema = super::schema();
    assert_eq!(
        schema["commands"]["lookup"]["output"]["properties"]["latitude"]["type"],
        "number"
    );
}
