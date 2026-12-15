use super::{
    CommentBatch, CommentCreate, CommentId, CommentRecord, CommentRecordModel, Method, RecordId,
    requests,
};
use uuid::Uuid;
#[test]
fn recipes_preserve_record_query_and_request_bodies() {
    let id = CommentId::from_uuid(Uuid::from_u128(1));
    let record_id = RecordId::from_uuid(Uuid::from_u128(2));
    let record = CommentRecord {
        record_id,
        record_model: CommentRecordModel::RiskUnit,
    };
    let read = requests::read_record(&record);
    assert_eq!(read.method, Method::GET);
    assert_eq!(read.path, "/api/comments/v2/comments");
    assert_eq!(
        read.query.unwrap(),
        vec![
            ("recordId".into(), record_id.to_string()),
            ("recordModel".into(), "RISK_UNIT".into())
        ]
    );
    let create = CommentCreate {
        content: "hello".into(),
        record_id,
        record_model: CommentRecordModel::RiskUnit,
    };
    let req = requests::create(&create);
    assert_eq!(
        serde_json::to_value(req.body).unwrap()["recordId"],
        record_id.to_string()
    );
    let batch = CommentBatch {
        record_model: CommentRecordModel::RiskUnit,
        items: vec![],
    };
    assert_eq!(
        requests::batch(&batch).path,
        "/api/comments/v2/comments/batch"
    );
    assert_eq!(requests::delete(id).method, Method::DELETE);
    assert_eq!(
        requests::get(id).path,
        format!("/api/comments/v2/comments/{id}")
    );
    assert_eq!(requests::delete_record(&record).method, Method::DELETE);
}
