use super::{Status, StatusGroup, StatusSet, requests};
use reqwest::Method;
use serde_json::json;

#[test]
fn recipes_use_published_paths() {
    let status = requests::list();
    assert_eq!(status.method, Method::GET);
    assert_eq!(status.path, "/api/statuses/v1/statuses");
    assert!(status.body.is_none());
    let groups = requests::groups();
    assert_eq!(groups.method, Method::GET);
    assert_eq!(groups.path, "/api/statuses/v1/status-groups");
    let sets = requests::sets();
    assert_eq!(sets.method, Method::GET);
    assert_eq!(sets.path, "/api/statuses/v1/status-sets");
}

#[test]
fn responses_deserialize_and_preserve_wire_names() {
    let id = "00000000-0000-0000-0000-000000000001";
    let status = json!({"id":id,"name":"Complete","description":"Done","statusGroupId":id,"queryId":id,"isAchieved":true,"position":0});
    let group = json!({"id":id,"name":"Group","statusSetId":null,"warnings":0,"position":1});
    let set = json!({"id":id,"name":"Set","reportingPeriodId":null,"warnings":2,"position":0});
    assert_eq!(
        serde_json::to_value(serde_json::from_value::<Status>(status.clone()).unwrap()).unwrap(),
        status
    );
    assert_eq!(
        serde_json::to_value(serde_json::from_value::<StatusGroup>(group.clone()).unwrap())
            .unwrap(),
        group
    );
    assert_eq!(
        serde_json::to_value(serde_json::from_value::<StatusSet>(set.clone()).unwrap()).unwrap(),
        set
    );
    assert!(
        serde_json::from_value::<StatusGroup>(
            json!({"id":id,"name":"Group","statusSetId":null,"warnings":-1,"position":1})
        )
        .is_err()
    );
}
