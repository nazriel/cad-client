use super::*;
#[test]
fn pagination_preserves_order() {
    assert_eq!(
        pagination(2, 25, Some("createdOn"))[2],
        ("order".into(), "createdOn".into())
    );
}
#[test]
fn patches_distinguish_omission_from_null() {
    let x: MatchingRequestUpdate = serde_json::from_str(r#"{"sheetName":null}"#).unwrap();
    assert_eq!(
        serde_json::to_value(x).unwrap(),
        serde_json::json!({"sheetName":null})
    );
}
#[test]
fn rejects_empty_result_ids() {
    assert!(
        serde_json::from_str::<MatchingResultsStatusUpdate>(
            r#"{"resultIds":[],"status":"ACTIVE"}"#
        )
        .is_err()
    );
}
