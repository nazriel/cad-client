use super::*;
use uuid::Uuid;
#[test]
fn requests_use_correct_paths_and_matching_theme_id() {
    let id = SystemThemeId::from_uuid(Uuid::from_u128(1));
    let input = SystemThemeInput {
        primary_color: "#000000".into(),
        text_color: "#ffffff".into(),
        is_logo_only: false,
        contact_email: String::new(),
        support_url: String::new(),
        favicon_url: String::new(),
        logo: None,
    };
    assert_eq!(requests::list().path, "/api/settings/v1/system-themes");
    assert_eq!(requests::theme().path, "/api/settings/v1/theme");
    let update = requests::update(id, &input);
    assert_eq!(update.method, Method::PUT);
    assert_eq!(update.path, format!("/api/settings/v1/system-themes/{id}"));
    let body = serde_json::to_value(update.body).unwrap();
    assert_eq!(body["id"], id.to_string());
    assert!(body["logo"].is_null());
    assert!(body.get("invertLogoColors").is_none());
}
