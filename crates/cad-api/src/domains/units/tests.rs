use super::{UnitClassSlug, UnitInput, requests};
use crate::ids::UnitId;
use reqwest::Method;
use serde_json::json;
use uuid::Uuid;

#[test]
fn recipes_preserve_paths_filter_and_update_id() {
    let id = UnitId::from(Uuid::nil());
    let input = UnitInput {
        name: "kg".into(),
        sequence: 0.5,
        visible: true,
    };
    let list = requests::list(Some("kg & m"));
    assert_eq!(list.method, Method::GET);
    assert_eq!(
        list.query,
        Some(vec![("name_equals".into(), "kg & m".into())])
    );
    assert_eq!(requests::classes().path, "/api/units/v1/unit-classes");
    assert_eq!(requests::get(id).path, format!("/api/units/v1/units/{id}"));
    assert_eq!(requests::create(&input).method, Method::POST);
    let update = requests::update(id, &input);
    assert_eq!(update.method, Method::PUT);
    assert_eq!(
        serde_json::to_value(update.body.unwrap()).unwrap(),
        json!({"id":id,"name":"kg","sequence":0.5,"visible":true})
    );
    assert_eq!(requests::delete(id).method, Method::DELETE);
    assert!(
        UnitInput {
            sequence: -1.0,
            ..input
        }
        .validate()
        .is_err()
    );
    assert!(
        serde_json::from_value::<UnitInput>(
            json!({"name":"kg","sequence":0,"visible":true,"id":id})
        )
        .is_err()
    );
    assert_eq!(
        serde_json::to_value(UnitClassSlug::WeightDistance).unwrap(),
        "WEIGHT_DISTANCE"
    );
}
