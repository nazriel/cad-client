#[test]
fn schema_describes_simulation_and_pagination() {
    let schema = super::schema();
    assert_eq!(schema["resource"], "simulation");
    assert_eq!(schema["commands"]["results"]["options"][1]["maximum"], 1000);
    assert!(
        schema["commands"]["update"]["input"]["properties"]
            .get("id")
            .is_none()
    );
}
