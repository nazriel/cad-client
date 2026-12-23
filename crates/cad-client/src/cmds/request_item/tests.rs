#[test]
fn schema_describes_requests_and_hides_server_owned_ids() {
    let doc = super::schema();
    assert!(
        doc["commands"]["create"]["input"]["properties"]
            .get("id")
            .is_none()
    );
    assert_eq!(doc["commands"]["send-emails"]["confirmationRequired"], true);
    assert!(doc["commands"]["status-counts"].is_object());
}

#[test]
fn schema_identifies_positional_ids_for_item_commands() {
    let doc = super::schema();
    for command in [
        "get",
        "update",
        "delete",
        "email-preview",
        "send-emails",
        "set-status",
        "set-template",
    ] {
        assert_eq!(doc["commands"][command]["idArgument"], "<id>", "{command}");
    }
}
