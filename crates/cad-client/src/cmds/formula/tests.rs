#[test]
fn schema_describes_formula_collection() {
    let schema = super::schema();
    assert_eq!(schema["commands"]["list"]["output"]["type"], "array");
}
