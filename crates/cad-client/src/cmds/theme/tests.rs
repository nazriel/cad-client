#[test]
fn schema_describes_singleton_read() {
    let s = super::schema();
    assert_eq!(s["cardinality"], "singleton");
    assert_eq!(s["commands"]["read"]["mutates"], false);
}
