#[test]
fn schema_hides_server_id_and_describes_revenue() {
    let s = super::schema();
    assert!(
        s["commands"]["create"]["input"]["properties"]
            .get("id")
            .is_none()
    );
    assert!(
        s["commands"]["create"]["input"]["properties"]
            .get("revenueValue")
            .is_some()
    );
}
