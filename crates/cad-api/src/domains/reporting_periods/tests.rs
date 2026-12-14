use jiff::civil::date;
use reqwest::Method;
use schemars::schema_for;
use serde_json::json;
use uuid::Uuid;

use super::{
    DUPLICATION_PATH, DUPLICATION_STATUS_PATH, DuplicationOptions, REPORTING_PERIOD_DETAILS_SUFFIX,
    REPORTING_PERIODS_PATH, ReportingPeriod, ReportingPeriodCreate, ReportingPeriodDuplicate,
    ReportingPeriodInputError, ReportingPeriodReplacement, requests,
};
use crate::ids::{DuplicationStatusId, ReportingPeriodId};

#[test]
fn create_serializes_with_camel_case_contract() {
    let input = ReportingPeriodCreate::new(
        "FY 2026",
        "FY26",
        date(2026, 1, 1),
        date(2026, 12, 31),
        false,
    )
    .expect("valid reporting period");

    assert_eq!(
        serde_json::to_value(input).expect("serializable"),
        json!({
            "description": "FY 2026",
            "shortName": "FY26",
            "startDate": "2026-01-01",
            "endDate": "2026-12-31",
            "isLocked": false
        })
    );
}

#[test]
fn input_rejects_unknown_fields() {
    let error = serde_json::from_value::<ReportingPeriodCreate>(json!({
        "description": "FY 2026",
        "shortName": "FY26",
        "startDate": "2026-01-01",
        "endDate": "2026-12-31",
        "isLocked": false,
        "id": Uuid::nil()
    }))
    .expect_err("the CLI input must not accept a server-managed id");

    assert!(error.to_string().contains("unknown field"));
}

#[test]
fn deserialize_preserves_date_range_invariant() {
    let error = serde_json::from_value::<ReportingPeriodCreate>(json!({
        "description": "bad",
        "shortName": "BAD",
        "startDate": "2026-12-31",
        "endDate": "2026-01-01",
        "isLocked": false
    }))
    .expect_err("invalid date range must fail");

    assert!(error.to_string().contains("must not be later"));
}

#[test]
fn constructor_rejects_long_short_name() {
    let error = ReportingPeriodCreate::new(
        "FY 2026",
        "TOO-LONG",
        date(2026, 1, 1),
        date(2026, 12, 31),
        false,
    )
    .expect_err("long short name must fail");

    assert_eq!(error, ReportingPeriodInputError::ShortNameTooLong);
}

#[test]
fn request_recipes_define_the_reporting_period_http_contract_once() {
    let reporting_period_id = ReportingPeriodId::from(Uuid::nil());
    let duplication_status_id = DuplicationStatusId::from(Uuid::nil());
    let create_input = ReportingPeriodCreate::new(
        "FY 2026",
        "FY26",
        date(2026, 1, 1),
        date(2026, 12, 31),
        false,
    )
    .expect("valid reporting period");
    let replacement = ReportingPeriodReplacement::from(create_input.clone());
    let duplicate_input = ReportingPeriodDuplicate::new(
        reporting_period_id,
        create_input.clone(),
        DuplicationOptions::default(),
    );

    let list = requests::list();
    assert_eq!(list.method, Method::GET);
    assert_eq!(list.path, REPORTING_PERIODS_PATH);

    let get = requests::get(reporting_period_id);
    assert_eq!(get.method, Method::GET);
    assert_eq!(
        get.path,
        format!("{REPORTING_PERIODS_PATH}/{reporting_period_id}")
    );

    let details = requests::details(reporting_period_id);
    assert_eq!(details.method, Method::GET);
    assert_eq!(
        details.path,
        format!("{REPORTING_PERIODS_PATH}/{reporting_period_id}/{REPORTING_PERIOD_DETAILS_SUFFIX}")
    );

    let create = requests::create(&create_input);
    assert_eq!(create.method, Method::POST);
    assert_eq!(create.path, REPORTING_PERIODS_PATH);

    let replace = requests::replace(reporting_period_id, &replacement);
    assert_eq!(replace.method, Method::PUT);
    assert_eq!(
        replace.path,
        format!("{REPORTING_PERIODS_PATH}/{reporting_period_id}")
    );
    assert_eq!(
        serde_json::to_value(replace.body.expect("replace has a body"))
            .expect("replacement wire serializes")["id"],
        json!(reporting_period_id)
    );

    let delete = requests::delete(reporting_period_id);
    assert_eq!(delete.method, Method::DELETE);
    assert_eq!(
        delete.path,
        format!("{REPORTING_PERIODS_PATH}/{reporting_period_id}")
    );

    let duplicate = requests::duplicate(&duplicate_input);
    assert_eq!(duplicate.method, Method::POST);
    assert_eq!(duplicate.path, DUPLICATION_PATH);

    let duplication_status = requests::duplication_status(duplication_status_id);
    assert_eq!(duplication_status.method, Method::GET);
    assert_eq!(
        duplication_status.path,
        format!("{DUPLICATION_STATUS_PATH}/{duplication_status_id}")
    );
}

#[test]
fn a_calendar_date_field_is_described_as_a_date() {
    let schema = serde_json::to_value(schema_for!(ReportingPeriod)).expect("serializable");

    assert_eq!(schema["properties"]["startDate"]["type"], "string");
    assert_eq!(schema["properties"]["startDate"]["format"], "date");
}

#[test]
fn reporting_period_inputs_and_duplication_status_keep_temporal_formats() {
    for schema in [
        schema_for!(ReportingPeriodCreate),
        schema_for!(ReportingPeriodReplacement),
    ] {
        let schema = serde_json::to_value(schema).expect("serializable schema");
        let input = &schema["$defs"]["ReportingPeriodInput"];
        for field in ["startDate", "endDate"] {
            assert_eq!(input["properties"][field]["type"], "string");
            assert_eq!(input["properties"][field]["format"], "date");
        }
    }
    let schema =
        serde_json::to_value(schema_for!(super::DuplicationStatus)).expect("serializable schema");
    assert_eq!(
        schema["properties"]["sharedTaskStatusUpdatedOn"]["type"],
        "string"
    );
    assert_eq!(
        schema["properties"]["sharedTaskStatusUpdatedOn"]["format"],
        "date-time"
    );
}

#[test]
fn duplicate_input_round_trips_the_published_flattened_contract() {
    let value = json!({
        "description":"FY 2026", "shortName":"FY26", "startDate":"2026-01-01",
        "endDate":"2026-12-31", "isLocked":false, "duplicatedReportingPeriodId":Uuid::nil(),
        "duplicateEntries":true, "duplicateNotes":false, "duplicateAttachments":true
    });
    let input: ReportingPeriodDuplicate = serde_json::from_value(value.clone()).unwrap();
    assert_eq!(serde_json::to_value(input).unwrap(), value);
    let mut invalid = value.clone();
    invalid["shortName"] = json!("too-long");
    assert!(serde_json::from_value::<ReportingPeriodDuplicate>(invalid).is_err());
    let mut unknown = value;
    unknown["unexpected"] = json!(true);
    assert!(serde_json::from_value::<ReportingPeriodDuplicate>(unknown).is_err());
}
