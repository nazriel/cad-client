#[test]
fn schema_exposes_typed_create_and_status_inputs() {
    let s = super::schema();
    assert!(s["commands"]["create"]["input"]["properties"]["reportingPeriodId"].is_object());
    assert!(s["commands"]["set-status"]["input"].is_object());
    assert_eq!(s["commands"]["remove-status"]["statusCode"], 2);
}
