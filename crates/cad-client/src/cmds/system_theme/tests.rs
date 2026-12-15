#[test]
fn schema_hides_server_owned_fields() {
    let s = super::schema();
    let p = &s["commands"]["update"]["input"]["properties"];
    assert!(p.get("id").is_none());
    assert!(p.get("invertLogoColors").is_none());
}
