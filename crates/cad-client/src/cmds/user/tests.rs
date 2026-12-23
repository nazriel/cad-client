#[test]
fn schema_describes_selected_company_and_user_input() {
    let schema = super::schema();
    let input = &schema["commands"]["create"]["input"];
    assert!(input["properties"].get("companyId").is_none());
    assert!(input["properties"].get("firstName").is_some());
    assert_eq!(
        input["properties"]["email"]["$ref"],
        "#/$defs/RequiredEmail"
    );
    assert!(
        schema["$defs"]["RequiredEmail"]["type"]
            .as_array()
            .unwrap()
            .iter()
            .any(|kind| kind == "null")
    );
    assert!(
        input["required"]
            .as_array()
            .unwrap()
            .iter()
            .any(|field| field == "email")
    );
    assert!(
        schema["commands"]["create"]["output"]["properties"]
            .get("companyId")
            .is_some()
    );
}

#[test]
fn update_schema_excludes_id_and_uses_update_response() {
    let schema = super::schema();
    let update = &schema["commands"]["update"];
    assert!(update["input"]["properties"].get("id").is_none());
    assert!(
        update["output"]["properties"]
            .get("loginSecurity")
            .is_none()
    );
    assert!(update["output"]["properties"].get("companyId").is_some());
}
