#[test]
fn schema_has_single_record_null_and_batch_constraint() {
    let s = super::schema();
    assert_eq!(s["commands"]["delete"]["confirmationRequired"], true);
    assert_eq!(
        s["commands"]["create-batch"]["input"]["properties"]["items"]["minItems"],
        1
    );
    assert!(s["commands"]["read-record"]["output"].is_object());
}
