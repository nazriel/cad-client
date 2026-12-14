#[test]
fn schema_describes_preview() {
    let schema = super::schema();
    assert_eq!(schema["resource"], "import-preview");
    assert_eq!(schema["commands"]["mapped"]["options"][1]["maximum"], 250);
}
