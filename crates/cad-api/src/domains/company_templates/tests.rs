use reqwest::Method;

use super::{COMPANY_TEMPLATES_PATH, requests};

#[test]
fn list_recipe_preserves_the_normalized_template_path() {
    let list = requests::list();
    assert_eq!(list.method, Method::GET);
    assert_eq!(list.path, COMPANY_TEMPLATES_PATH);
    assert!(list.body.is_none());
}

#[test]
fn template_creation_timestamp_keeps_its_date_time_schema() {
    let schema = serde_json::to_value(schemars::schema_for!(super::TemplateCompany))
        .expect("serializable schema");
    assert_eq!(schema["properties"]["createdAt"]["type"], "string");
    assert_eq!(schema["properties"]["createdAt"]["format"], "date-time");
}
