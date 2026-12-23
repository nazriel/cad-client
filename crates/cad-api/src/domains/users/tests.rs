use reqwest::Method;
use serde_json::json;
use uuid::Uuid;

use super::{User, requests};
use crate::ids::UserId;

#[test]
fn request_recipe_defines_the_user_http_contract_once() {
    let user_id = UserId::from(Uuid::from_u128(0x42));

    let get = requests::get(user_id);
    assert_eq!(get.method, Method::GET);
    assert_eq!(
        get.path,
        "/api/accounts/v1/users/00000000-0000-0000-0000-000000000042"
    );
    assert!(get.query.is_none());
    assert!(get.body.is_none());
}

#[test]
fn user_reads_camel_case_and_a_null_email() {
    let user: User = serde_json::from_value(json!({
        "id": Uuid::nil(),
        "email": null,
        "firstName": "Ada",
        "lastName": "Lovelace"
    }))
    .expect("a user with a null email");
    assert_eq!(user.id, UserId::from(Uuid::nil()));
    assert!(user.email.is_none());
    assert_eq!(user.first_name.as_deref(), Some("Ada"));
    assert_eq!(user.last_name.as_deref(), Some("Lovelace"));
}

#[test]
fn user_ignores_fields_it_does_not_model() {
    let user: User = serde_json::from_value(json!({
        "id": Uuid::nil(),
        "email": "ada@example.com",
        "firstName": "Ada",
        "lastName": "Lovelace",
        "locale": "en",
        "roles": ["admin"]
    }))
    .expect("unknown fields are ignored");
    assert_eq!(user.email.as_deref(), Some("ada@example.com"));
}

#[test]
fn create_request_uses_selected_company_and_camel_case() {
    let input: super::UserCreate = serde_json::from_value(json!({
        "firstName": "Ada", "lastName": "Lovelace", "email": "ada@example.com",
        "isAdmin": false, "isReadonly": false, "isReadonlyLimited": false
    }))
    .unwrap();
    let request = requests::create(&input, crate::ids::CompanyId::from(Uuid::nil()));
    assert_eq!(request.method, Method::POST);
    assert_eq!(request.path, "/api/accounts/v1/users");
    assert_eq!(
        serde_json::to_value(request.body.unwrap()).unwrap(),
        json!({
            "firstName": "Ada", "lastName": "Lovelace", "email": "ada@example.com",
            "isAdmin": false, "isReadonly": false, "isReadonlyLimited": false,
            "language": "EN", "companyId": Uuid::nil()
        })
    );
    assert!(
        serde_json::from_value::<super::UserCreate>(json!({
            "firstName":"Ada", "lastName":"Lovelace", "isAdmin":false,
            "isReadonly":false, "isReadonlyLimited":false
        }))
        .is_err()
    );
}

#[test]
fn update_uses_the_same_user_id_in_path_and_body() {
    let id = UserId::from(Uuid::from_u128(42));
    let input: super::UserCreate = serde_json::from_value(json!({"firstName":"Ada", "lastName":"Lovelace", "email":null, "isAdmin":false, "isReadonly":true, "isReadonlyLimited":false, "language":"FR"})).unwrap();
    let request = requests::update(id, &input);
    assert_eq!(request.method, Method::PUT);
    assert_eq!(request.path, format!("/api/accounts/v1/users/{id}"));
    assert_eq!(
        serde_json::to_value(request.body.unwrap()).unwrap(),
        json!({"id":id, "firstName":"Ada", "lastName":"Lovelace", "email":null, "isAdmin":false, "isReadonly":true, "isReadonlyLimited":false, "language":"FR"})
    );
}
