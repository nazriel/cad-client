use reqwest::Method;
use serde_json::json;
use uuid::Uuid;

use crate::ids::{OrganizationalUnitId, ReportingPeriodId};

use super::{
    InventoryExportInput, InventoryExportPage, REPORTS_PATH, ReportCreate, ReportDownload,
    ReportFileType, ReportLanguage, ReportType, ReportUpdate, requests,
};

#[test]
fn request_recipes_define_the_report_http_contract_once() {
    let list = requests::list();
    assert_eq!(list.method, Method::GET);
    assert_eq!(list.path, REPORTS_PATH);
    assert!(list.query.is_none());
    assert!(list.body.is_none());

    let id = crate::ids::ReportId::from(Uuid::nil());
    let get = requests::get(id);
    assert_eq!(get.method, Method::GET);
    assert_eq!(get.path, format!("{REPORTS_PATH}/{id}"));
    assert!(get.query.is_none());
    assert!(get.body.is_none());

    let period = ReportingPeriodId::from(Uuid::nil());
    let input = ReportCreate::new(
        "GHG 2026",
        OrganizationalUnitId::from(Uuid::nil()),
        period,
        period,
        ReportType::GhgProtocol,
    );
    let create = requests::create(&input);
    assert_eq!(create.method, Method::POST);
    assert_eq!(create.path, REPORTS_PATH);
    assert!(create.query.is_none());
    assert_eq!(create.body, Some(&input));

    let update = ReportUpdate {
        name: Some("Updated".into()),
        organizational_unit_id: None,
        reporting_period_id: None,
        base_reporting_period_id: None,
    };
    let request = requests::update(id, &update);
    assert_eq!(request.method, Method::PUT);
    assert_eq!(
        serde_json::to_value(request.body.unwrap()).unwrap(),
        json!({"id":id,"name":"Updated","organizationalUnitId":null,"reportingPeriodId":null,"baseReportingPeriodId":null})
    );
    assert_eq!(requests::delete(id).method, Method::DELETE);
}

#[test]
fn create_uses_exact_backend_enums_and_english_default() {
    let period = ReportingPeriodId::from(Uuid::nil());
    let input = ReportCreate::new(
        "GHG 2026",
        OrganizationalUnitId::from(Uuid::nil()),
        period,
        period,
        ReportType::GhgProtocol,
    );

    assert_eq!(input.language, ReportLanguage::EnGb);
    assert_eq!(serde_json::to_value(ReportLanguage::EnUs).unwrap(), "EN_US");
    assert_eq!(
        serde_json::to_value(input).expect("serializable"),
        json!({
            "name": "GHG 2026",
            "organizationalUnitId": Uuid::nil(),
            "reportingPeriodId": Uuid::nil(),
            "baseReportingPeriodId": Uuid::nil(),
            "reportType": "GHG_PROTOCOL",
            "language": "EN_GB"
        })
    );
}

#[test]
fn language_defaults_when_missing_from_create_json() {
    let input: ReportCreate = serde_json::from_value(json!({
        "name": "CAD 2026",
        "organizationalUnitId": Uuid::nil(),
        "reportingPeriodId": Uuid::nil(),
        "baseReportingPeriodId": Uuid::nil(),
        "reportType": "CARBON_ALT_DELETE"
    }))
    .expect("valid create payload");

    assert_eq!(input.language, ReportLanguage::EnGb);
}

#[test]
fn report_download_debug_redacts_the_url() {
    let download = ReportDownload {
        id: Uuid::nil(),
        url: "https://example.invalid/?secret=token".into(),
    };
    assert!(!format!("{download:?}").contains("token"));
    assert_eq!(serde_json::to_value(ReportFileType::Pdf).unwrap(), "PDF");
}

#[test]
fn inventory_export_defaults_and_preserves_additional_columns() {
    let input: InventoryExportInput = serde_json::from_value(json!({})).unwrap();
    assert_eq!(input.limit, 100);
    let response = json!({"total":1,"items":[{"id":Uuid::nil(),"description":"Fuel","startDate":"2026-01-01","endDate":"2026-12-31","extra":42}],"nextCursor":null});
    let page: InventoryExportPage = serde_json::from_value(response.clone()).unwrap();
    assert_eq!(serde_json::to_value(page).unwrap(), response);
}
