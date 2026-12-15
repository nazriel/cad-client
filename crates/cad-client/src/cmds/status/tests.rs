use super::schema;

#[test]
fn schema_describes_each_read_only_collection() {
    let schema = schema();
    for name in ["list", "list-groups", "list-sets"] {
        assert_eq!(schema["commands"][name]["mutates"], false);
        assert_eq!(schema["commands"][name]["output"]["type"], "array");
    }
    assert!(schema["$defs"]["Status"]["properties"]["statusGroupId"].is_object());
}

#[test]
fn tree_resolves_relationships_sorts_and_retains_orphans() {
    use super::tree::StatusTree;
    use serde_json::json;
    let set = "00000000-0000-0000-0000-000000000001";
    let group = "00000000-0000-0000-0000-000000000002";
    let missing = "00000000-0000-0000-0000-000000000003";
    let sets = serde_json::from_value(
        json!([{"id":set,"name":"Set","reportingPeriodId":null,"warnings":0,"position":0}]),
    )
    .unwrap();
    let groups = serde_json::from_value(json!([
        {"id":group,"name":"Group","statusSetId":set,"warnings":1,"position":0},
        {"id":missing,"name":"Orphan","statusSetId":null,"warnings":0,"position":1}
    ]))
    .unwrap();
    let statuses = serde_json::from_value(json!([
        {"id":missing,"name":"Later","description":"","statusGroupId":group,"queryId":set,"isAchieved":false,"position":2},
        {"id":set,"name":"First","description":"0 entries with missing data","statusGroupId":group,"queryId":set,"isAchieved":true,"position":0},
        {"id":group,"name":"Orphan status","description":"Orphan details","statusGroupId":set,"queryId":set,"isAchieved":false,"position":1}
    ])).unwrap();
    let tree = serde_json::to_value(StatusTree::build(sets, groups, statuses).unwrap()).unwrap();
    assert_eq!(tree["sets"][0]["groups"][0]["statuses"][0]["name"], "First");
    assert_eq!(tree["sets"][0]["groups"][0]["statuses"][1]["name"], "Later");
    assert_eq!(tree["unassignedGroups"][0]["name"], "Orphan");
    assert_eq!(tree["unassignedStatuses"][0]["name"], "Orphan status");
    let rows = super::tree_table_rows(&tree).unwrap();
    let rows = rows.as_array().unwrap();
    assert_eq!(rows[0]["hierarchy"], "Set");
    assert_eq!(rows[0]["warnings (API value)"], 0);
    assert!(rows[0]["OK?"].is_null());
    assert_eq!(rows[1]["hierarchy"], "+-- Group");
    assert_eq!(rows[1]["warnings (API value)"], 1);
    assert_eq!(rows[2]["hierarchy"], "    +-- First");
    assert_eq!(rows[2]["OK?"], "ok");
    assert_eq!(rows[2]["description"], "0 entries with missing data");
    assert!(rows[2]["warnings (API value)"].is_null());
    assert_eq!(rows[3]["hierarchy"], "    +-- Later");
    assert_eq!(rows[3]["OK?"], "not-ok");
    assert_eq!(rows[4]["hierarchy"], "Unassigned groups");
    assert_eq!(rows[5]["hierarchy"], "+-- Orphan");
    assert_eq!(rows[6]["hierarchy"], "Unassigned statuses");
    assert_eq!(rows[7]["hierarchy"], "+-- Orphan status");
    assert_eq!(rows[7]["description"], "Orphan details");
    assert!(schema()["commands"]["tree"]["output"].is_object());
}
