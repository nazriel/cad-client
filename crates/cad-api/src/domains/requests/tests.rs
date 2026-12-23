use super::*;
use serde_json::json;
use uuid::Uuid;

fn item_json() -> serde_json::Value {
    json!({"id":Uuid::nil(),"organizationalUnitId":Uuid::nil(),"reportingPeriodId":Uuid::nil(),"itemNumber":1,"description":"Electricity","emailBody":"Please supply data","requestItemStatus":"DRAFT","requestDeadline":"2027-12-31","templateType":"NO_TEMPLATE","templateDocumentId":null,"sourceRequestItemId":null,"emails":["user@example.com"],"activityCategoryId":null,"datasetVersionId":null,"dataLandingPageToken":null,"isDefaultEmailBody":false,"dataDocumentId":null})
}
#[test]
fn request_item_round_trips_the_published_model() {
    let item: RequestItem = serde_json::from_value(item_json()).unwrap();
    assert_eq!(serde_json::to_value(item).unwrap(), item_json());
}
#[test]
fn update_body_uses_the_same_id_as_the_path() {
    let item: RequestItem = serde_json::from_value(item_json()).unwrap();
    let id = RequestItemId::from(Uuid::nil());
    let body = serde_json::to_value(UpdateBody {
        input: &item.fields,
        id,
    })
    .unwrap();
    assert_eq!(body["id"], json!(Uuid::nil()));
    assert!(serde_json::from_value::<RequestItemInput>(body).is_err());
}
