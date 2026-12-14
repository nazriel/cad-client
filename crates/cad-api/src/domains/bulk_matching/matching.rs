//! Types for bulk-matching workflows.
use crate::ids::{
    CompanyId, DatasetId, DatasetVersionId, DocumentId, EmissionFactorId, MatchingRequestId,
    MatchingResultId, UnitId, UserId,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
#[allow(clippy::option_option)]
fn present<'de, D, T>(deserializer: D) -> Result<Option<Option<T>>, D::Error>
where
    D: serde::Deserializer<'de>,
    T: Deserialize<'de>,
{
    Option::<T>::deserialize(deserializer).map(Some)
}
fn result_ids<'de, D>(deserializer: D) -> Result<Vec<MatchingResultId>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let ids = Vec::<MatchingResultId>::deserialize(deserializer)?;
    if !(1..=4000).contains(&ids.len()) {
        return Err(serde::de::Error::custom(
            "resultIds must contain between 1 and 4000 IDs",
        ));
    }
    Ok(ids)
}
/// A spreadsheet preview cell.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(untagged)]
pub enum PreviewCell {
    String(String),
    Integer(i64),
    Number(f64),
    Boolean(bool),
    Null(()),
}
/// Status of a matching result.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ResultStatus {
    Active,
    Deleted,
}
/// Bulk matching request or response data.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct MatchingRequestCreate {
    /// documentId.
    #[schemars(with = "String")]
    pub document_id: DocumentId,
    /// datasetIds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(with = "Option<Vec<String>>")]
    pub dataset_ids: Option<Vec<DatasetId>>,
}
/// Bulk matching request or response data.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct MatchingRequestUpdate {
    /// sheetName.
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub sheet_name: Option<Option<String>>,
    /// sheetRange.
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub sheet_range: Option<Option<String>>,
    /// datasetIds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(with = "Option<Vec<String>>")]
    pub dataset_ids: Option<Vec<DatasetId>>,
}
/// Bulk matching request or response data.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct MatchingRequestResponse {
    /// id.
    #[schemars(with = "String")]
    pub id: MatchingRequestId,
    /// createdOn.
    pub created_on: String,
    /// userId.
    #[schemars(with = "String")]
    pub user_id: UserId,
    /// status.
    pub status: MatchingRequestStatus,
    /// linesCount.
    pub lines_count: Option<i64>,
    /// stage.
    pub stage: MatchingRequestStage,
    /// fileMetadata.
    pub file_metadata: Option<MatchingRequestFileMetadataResponse>,
    /// documentId.
    #[schemars(with = "String")]
    pub document_id: DocumentId,
    /// companyId.
    #[schemars(with = "String")]
    pub company_id: CompanyId,
    /// sheetName.
    pub sheet_name: Option<String>,
    /// sheetRange.
    pub sheet_range: Option<String>,
    /// datasetIds.
    #[schemars(with = "Vec<String>")]
    pub dataset_ids: Vec<DatasetId>,
}
/// Bulk matching request or response data.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct MatchingRequestHistoryResponse {
    /// id.
    #[schemars(with = "String")]
    pub id: MatchingRequestId,
    /// createdOn.
    pub created_on: String,
    /// userId.
    #[schemars(with = "String")]
    pub user_id: UserId,
    /// status.
    pub status: MatchingRequestStatus,
    /// linesCount.
    pub lines_count: Option<i64>,
    /// createdByUserFullName.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_by_user_full_name: Option<String>,
    /// documentId.
    #[schemars(with = "String")]
    pub document_id: DocumentId,
}
/// Bulk matching request or response data.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct MatchingRequestFileMetadataResponse {
    /// sheets.
    pub sheets: Vec<MatchingRequestSheetResponse>,
}
/// Bulk matching request or response data.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct MatchingRequestSheetResponse {
    /// name.
    pub name: String,
    /// position.
    pub position: i64,
    /// maxRange.
    pub max_range: Option<String>,
    /// suggestedRange.
    pub suggested_range: Option<String>,
}
/// Bulk matching request or response data.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct MatchingRequestTrackingResponse {
    /// requestStatus.
    pub request_status: MatchingRequestStatus,
    /// stage.
    pub stage: MatchingRequestStage,
    /// processedRows.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub processed_rows: Option<i64>,
    /// totalRows.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub total_rows: Option<i64>,
    /// percent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub percent: Option<f64>,
    /// message.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}
/// Bulk matching request or response data.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct MatchingResultResponse {
    /// id.
    #[schemars(with = "String")]
    pub id: MatchingResultId,
    /// originalData.
    pub original_data: std::collections::BTreeMap<String, serde_json::Value>,
    /// confidence.
    pub confidence: MatchingConfidence,
    /// confidenceReason.
    pub confidence_reason: Option<String>,
    /// matchingRequestId.
    #[schemars(with = "String")]
    pub matching_request_id: MatchingRequestId,
    /// datasetId.
    #[schemars(with = "Option<String>")]
    pub dataset_id: Option<DatasetId>,
    /// datasetVersionId.
    #[schemars(with = "Option<String>")]
    pub dataset_version_id: Option<DatasetVersionId>,
    /// emissionFactorId.
    #[schemars(with = "Option<String>")]
    pub emission_factor_id: Option<EmissionFactorId>,
    /// keyword.
    pub keyword: Option<String>,
    /// attribute.
    pub attribute: Option<String>,
    /// volume.
    pub volume: Option<f64>,
    /// unitId.
    #[schemars(with = "Option<String>")]
    pub unit_id: Option<UnitId>,
    /// status.
    pub status: ResultStatus,
    /// volumeNote.
    pub volume_note: Option<String>,
    /// fossilEmission.
    pub fossil_emission: Option<f64>,
    /// fossilEmissionFactor.
    pub fossil_emission_factor: Option<f64>,
}
/// Bulk matching request or response data.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct MatchingResultPatch {
    /// confidence.
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub confidence: Option<Option<MatchingConfidence>>,
    /// datasetId.
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    #[schemars(with = "Option<Option<String>>")]
    pub dataset_id: Option<Option<DatasetId>>,
    /// datasetVersionId.
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    #[schemars(with = "Option<Option<String>>")]
    pub dataset_version_id: Option<Option<DatasetVersionId>>,
    /// keyword.
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub keyword: Option<Option<String>>,
    /// attribute.
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub attribute: Option<Option<String>>,
    /// volume.
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub volume: Option<Option<f64>>,
    /// unitId.
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    #[schemars(with = "Option<Option<String>>")]
    pub unit_id: Option<Option<UnitId>>,
}
/// Bulk matching request or response data.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct MatchingResultsUpdate {
    /// resultIds.
    #[serde(deserialize_with = "result_ids")]
    #[schemars(with = "Vec<String>", length(min = 1, max = 4000))]
    pub result_ids: Vec<MatchingResultId>,
    /// changes.
    pub changes: MatchingResultPatch,
}
/// Bulk matching request or response data.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct MatchingResultsStatusUpdate {
    /// resultIds.
    #[serde(deserialize_with = "result_ids")]
    #[schemars(with = "Vec<String>", length(min = 1, max = 4000))]
    pub result_ids: Vec<MatchingResultId>,
    /// status.
    pub status: ResultStatus,
}
/// Bulk matching request or response data.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct MatchingResultsUpdateResponse {
    /// updatedCount.
    pub updated_count: i64,
}
/// Bulk matching request or response data.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct DocumentPreviewResponse {
    /// documentId.
    #[schemars(with = "String")]
    pub document_id: DocumentId,
    /// sheets.
    pub sheets: Vec<DocumentPreviewSheetResponse>,
    /// sheetName.
    pub sheet_name: Option<String>,
    /// range.
    pub range: Option<String>,
    /// headers.
    pub headers: Vec<String>,
    /// previewRowsHead.
    pub preview_rows_head: Vec<std::collections::BTreeMap<String, PreviewCell>>,
    /// previewRowsTail.
    pub preview_rows_tail: Vec<std::collections::BTreeMap<String, PreviewCell>>,
    /// total.
    pub total: i64,
    /// dataTypes.
    pub data_types: std::collections::BTreeMap<String, PreviewDataType>,
}
/// Bulk matching request or response data.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct DocumentPreviewSheetResponse {
    /// sheetName.
    pub sheet_name: String,
    /// range.
    pub range: Option<String>,
    /// maxRange.
    pub max_range: Option<String>,
}
/// Bulk matching request or response data.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct MatchingRequestPage {
    /// total.
    pub total: i64,
    /// items.
    pub items: Vec<MatchingRequestHistoryResponse>,
    /// page.
    pub page: i64,
    /// limit.
    pub limit: i64,
}
/// Bulk matching request or response data.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct MatchingResultPage {
    /// total.
    pub total: i64,
    /// items.
    pub items: Vec<MatchingResultResponse>,
    /// page.
    pub page: i64,
    /// limit.
    pub limit: i64,
}
/// Values returned by the bulk matching service.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub enum MatchingRequestStatus {
    /// `DRAFT`.
    #[serde(rename = "DRAFT")]
    Draft,
    /// `RUNNING`.
    #[serde(rename = "RUNNING")]
    Running,
    /// `DONE`.
    #[serde(rename = "DONE")]
    Done,
    /// `FAILED`.
    #[serde(rename = "FAILED")]
    Failed,
}
/// Values returned by the bulk matching service.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub enum MatchingRequestStage {
    /// `FILE_UPLOADED`.
    #[serde(rename = "FILE_UPLOADED")]
    FileUploaded,
    /// `SHEET_MAPPING_IN_PROGRESS`.
    #[serde(rename = "SHEET_MAPPING_IN_PROGRESS")]
    SheetMappingInProgress,
    /// `SHEET_MAPPING_DONE`.
    #[serde(rename = "SHEET_MAPPING_DONE")]
    SheetMappingDone,
    /// `SHEET_MAPPING_FAILED`.
    #[serde(rename = "SHEET_MAPPING_FAILED")]
    SheetMappingFailed,
    /// `ORIGINAL_PREVIEW_IN_PROGRESS`.
    #[serde(rename = "ORIGINAL_PREVIEW_IN_PROGRESS")]
    OriginalPreviewInProgress,
    /// `ORIGINAL_PREVIEW_DONE`.
    #[serde(rename = "ORIGINAL_PREVIEW_DONE")]
    OriginalPreviewDone,
    /// `ORIGINAL_PREVIEW_FAILED`.
    #[serde(rename = "ORIGINAL_PREVIEW_FAILED")]
    OriginalPreviewFailed,
    /// `READY_FOR_MATCHING`.
    #[serde(rename = "READY_FOR_MATCHING")]
    ReadyForMatching,
    /// `QUEUED`.
    #[serde(rename = "QUEUED")]
    Queued,
    /// `PROCESSING`.
    #[serde(rename = "PROCESSING")]
    Processing,
    /// `PARSING`.
    #[serde(rename = "PARSING")]
    Parsing,
    /// `MAPPING`.
    #[serde(rename = "MAPPING")]
    Mapping,
    /// `AUDITING`.
    #[serde(rename = "AUDITING")]
    Auditing,
    /// `RESULTS_PROCESSING`.
    #[serde(rename = "RESULTS_PROCESSING")]
    ResultsProcessing,
    /// `RESULTS_READY`.
    #[serde(rename = "RESULTS_READY")]
    ResultsReady,
    /// `MATCHING_FAILED`.
    #[serde(rename = "MATCHING_FAILED")]
    MatchingFailed,
}
/// Values returned by the bulk matching service.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub enum MatchingConfidence {
    /// `HIGH`.
    #[serde(rename = "HIGH")]
    High,
    /// `ACCEPTABLE`.
    #[serde(rename = "ACCEPTABLE")]
    Acceptable,
    /// `REVIEW_PROXY`.
    #[serde(rename = "REVIEW_PROXY")]
    ReviewProxy,
    /// `REVIEW`.
    #[serde(rename = "REVIEW")]
    Review,
    /// `NO_MATCH`.
    #[serde(rename = "NO_MATCH")]
    NoMatch,
}
/// Values returned by the bulk matching service.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub enum PreviewDataType {
    /// `string`.
    #[serde(rename = "string")]
    String,
    /// `number`.
    #[serde(rename = "number")]
    Number,
    /// `date`.
    #[serde(rename = "date")]
    Date,
    /// `boolean`.
    #[serde(rename = "boolean")]
    Boolean,
}
