//! Comments associated with platform records.
use crate::{
    Client, CompanyScoped, Error, Result,
    client::ClientCore,
    ids::{CommentId, RecordId},
    protocol::RequestSpec,
};
use reqwest::Method;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Type of record associated with a comment.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum CommentRecordModel {
    /// Allocation key.
    AllocationKey,
    /// Business metric value.
    BusinessMetricValue,
    /// Emission factor.
    EmissionFactor,
    /// Manipulation.
    Manipulation,
    /// Matching result.
    MatchingResult,
    /// Measurement.
    Measurement,
    /// Product.
    Product,
    /// Request item.
    RequestItem,
    /// Risk unit.
    RiskUnit,
    /// Simulation.
    Simulation,
    /// Target set.
    TargetSet,
}
/// A record to which a comment is attached.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CommentRecord {
    /// Record ID.
    #[schemars(with = "String")]
    pub record_id: RecordId,
    /// Record type.
    pub record_model: CommentRecordModel,
}
/// Input to create a comment.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CommentCreate {
    /// Comment text.
    pub content: String,
    /// Record ID.
    #[schemars(with = "String")]
    pub record_id: RecordId,
    /// Record type.
    pub record_model: CommentRecordModel,
}
/// Replacement comment text.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CommentContent {
    /// Comment text.
    pub content: String,
}
/// One item in a batch creation request.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CommentBatchItem {
    /// Comment text.
    pub content: String,
    /// Record ID.
    #[schemars(with = "String")]
    pub record_id: RecordId,
}
/// Comments to create for records of one type.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CommentBatch {
    /// Record type.
    pub record_model: CommentRecordModel,
    /// Nonempty batch.
    #[schemars(length(min = 1))]
    pub items: Vec<CommentBatchItem>,
}
/// A comment returned by the platform.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct Comment {
    /// Comment ID.
    #[schemars(with = "String")]
    pub id: CommentId,
    /// Comment text.
    pub content: String,
    /// Record ID.
    #[schemars(with = "String")]
    pub record_id: RecordId,
    /// Record type.
    pub record_model: CommentRecordModel,
}
mod requests {
    use super::{
        Comment, CommentBatch, CommentContent, CommentCreate, CommentId, CommentRecord, Method,
        RequestSpec,
    };
    const PATH: &str = "/api/comments/v2/comments";
    pub(super) fn get(id: CommentId) -> RequestSpec<(), Comment> {
        RequestSpec::new(Method::GET, format!("{PATH}/{id}"), None, None)
    }
    pub(super) fn create(input: &CommentCreate) -> RequestSpec<&CommentCreate, Comment> {
        RequestSpec::new(Method::POST, PATH, None, Some(input))
    }
    pub(super) fn batch(input: &CommentBatch) -> RequestSpec<&CommentBatch, Vec<Comment>> {
        RequestSpec::new(Method::POST, format!("{PATH}/batch"), None, Some(input))
    }
    pub(super) fn update(
        id: CommentId,
        input: &CommentContent,
    ) -> RequestSpec<&CommentContent, Comment> {
        RequestSpec::new(Method::PATCH, format!("{PATH}/{id}"), None, Some(input))
    }
    pub(super) fn delete(id: CommentId) -> RequestSpec<(), ()> {
        RequestSpec::new(Method::DELETE, format!("{PATH}/{id}"), None, None)
    }
    fn record_query(input: &CommentRecord) -> Vec<(String, String)> {
        vec![
            ("recordId".into(), input.record_id.to_string()),
            (
                "recordModel".into(),
                serde_json::to_value(input.record_model)
                    .expect("enum serialization")
                    .as_str()
                    .expect("string enum")
                    .to_owned(),
            ),
        ]
    }
    pub(super) fn read_record(input: &CommentRecord) -> RequestSpec<(), Option<Comment>> {
        RequestSpec::new(Method::GET, PATH, Some(record_query(input)), None)
    }
    pub(super) fn delete_record(input: &CommentRecord) -> RequestSpec<(), ()> {
        RequestSpec::new(Method::DELETE, PATH, Some(record_query(input)), None)
    }
}
/// Company-scoped comment operations.
#[derive(Clone, Copy)]
pub struct Comments<'a> {
    core: &'a ClientCore,
}
impl Comments<'_> {
    /// Get a comment by ID.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn get(&self, id: CommentId) -> Result<Comment> {
        self.core.execute(requests::get(id)).await
    }
    /// Read the comment for a record, if one exists.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn read_record(&self, input: &CommentRecord) -> Result<Option<Comment>> {
        self.core.execute(requests::read_record(input)).await
    }
    /// Create a comment.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn create(&self, input: &CommentCreate) -> Result<Comment> {
        self.core.execute(requests::create(input)).await
    }
    /// Create comments for multiple records.
    /// # Errors
    /// Returns an error for an empty batch or a failed request.
    pub async fn create_batch(&self, input: &CommentBatch) -> Result<Vec<Comment>> {
        if input.items.is_empty() {
            return Err(Error::InvalidInput {
                message: "comment batch must contain at least one item".into(),
            });
        }
        self.core.execute(requests::batch(input)).await
    }
    /// Replace comment text.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn update(&self, id: CommentId, input: &CommentContent) -> Result<Comment> {
        self.core.execute(requests::update(id, input)).await
    }
    /// Delete a comment by ID.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn delete(&self, id: CommentId) -> Result<()> {
        self.core.execute(requests::delete(id)).await
    }
    /// Delete the comment for a record.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn delete_record(&self, input: &CommentRecord) -> Result<()> {
        self.core.execute(requests::delete_record(input)).await
    }
}
impl Client<CompanyScoped> {
    /// Access comment operations.
    #[must_use]
    pub fn comments(&self) -> Comments<'_> {
        Comments { core: self.core() }
    }
}
#[cfg(test)]
mod tests;
