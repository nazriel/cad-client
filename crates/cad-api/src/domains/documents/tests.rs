use super::{
    DocumentId, DocumentRecord, DocumentRecordModel, DocumentRecords, Method, RecordId,
    metadata_requests,
};
use uuid::Uuid;
#[test]
fn metadata_routes_use_contract_paths_and_record_types() {
    let id = DocumentId::from_uuid(Uuid::from_u128(1));
    let record_id = RecordId::from_uuid(Uuid::from_u128(2));
    let record = DocumentRecord {
        record_id,
        record_model: DocumentRecordModel::RiskUnit,
    };
    assert_eq!(
        metadata_requests::get(id).path,
        format!("/api/documents/v1/documents/{id}")
    );
    let list = metadata_requests::list(&record);
    assert_eq!(list.method, Method::GET);
    assert_eq!(
        list.query.unwrap(),
        vec![
            ("recordId".into(), record_id.to_string()),
            ("recordModel".into(), "RISK_UNIT".into())
        ]
    );
    let records = DocumentRecords {
        record_ids: vec![record_id],
        record_model: DocumentRecordModel::RiskUnit,
    };
    assert_eq!(
        metadata_requests::link(id, &records).path,
        format!("/api/documents/v2/documents/{id}/link-records")
    );
    assert_eq!(
        metadata_requests::unlink(id, &records).path,
        format!("/api/documents/v1/documents/{id}/unlink-records")
    );
}
