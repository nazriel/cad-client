#[test]
fn schema_describes_required_filters_and_hazards() {
    let s = super::schema();
    assert_eq!(s["commands"]["list"]["options"][0]["required"], true);
    assert!(s["$defs"].get("RiskUnitResult").is_some());
}
