#[test]
fn schema_describes_patch_and_pagination() {
    let schema = super::schema();
    assert_eq!(schema["resource"], "import");
    assert_eq!(schema["commands"]["list"]["options"][1]["maximum"], 250);
    assert_eq!(
        schema["commands"]["update"]["input"]["additionalProperties"],
        false
    );
}
