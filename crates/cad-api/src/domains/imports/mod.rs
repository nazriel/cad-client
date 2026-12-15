//! Company import workflows.
mod columns;
mod preview;
mod sheets;
mod values;
use crate::{
    Client, CompanyScoped, Error, Result,
    client::ClientCore,
    ids::{ActivityCategoryId, DocumentId, ImportId, ReportingPeriodId, UserId},
    protocol::RequestSpec,
};
pub use columns::{
    AvailableColumn, AvailableColumns, ColumnMapping, ColumnMappingsInput, ImportColumns,
    ValueMappingType,
};
use jiff::Timestamp;
pub use preview::{
    AiAnnotation, AiBoundingBox, AiEntryMeasurement, AiExtraction, FormulaType, ImportPreview,
    MappedCell, MappedCellState, MappedPreview, MappedRow, OriginalPreview, ValidationIssues,
};
use reqwest::Method;
use schemars::JsonSchema;
use serde::{Deserialize, Deserializer, Serialize};
pub use sheets::{ImportSheets, SheetMapping, SheetRangeInput};
use uuid::Uuid;
pub use values::{
    EmissionFactorFingerprintMapping, ImportValues, MappedValue, ValueMapping, ValueMappingSource,
    ValueMappingUpdate,
};
const IMPORTS: &str = "/api/imports/v2/imports";
/// How the import maps emission factors.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum FactorMapping {
    ByKeywordAndDetails,
    ByFactorReference,
    CreateNewFactors,
    AiDocumentScreening,
}
/// Current stage of import processing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ImportStage {
    FileUploaded,
    SheetMappingInProgress,
    SheetMappingDone,
    SheetMappingFailed,
    OriginalPreviewInProgress,
    OriginalPreviewDone,
    OriginalPreviewFailed,
    AiExtractionInProgress,
    AiExtractionDone,
    AiExtractionFailed,
    ColumnMappingInProgress,
    ColumnMappingDone,
    ColumnMappingFailed,
    ValueMappingInProgress,
    ValueMappingDone,
    ValueMappingFailed,
    Queued,
    Processing,
    Failed,
    ReadyForImport,
    Imported,
}
/// Status of one source file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ImportFileStatus {
    Pending,
    Queued,
    Processing,
    Ready,
    Failed,
}
/// Input for a new import. Source documents must already be uploaded.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ImportCreate {
    /// Emission-factor mapping strategy.
    pub factor_mapping: FactorMapping,
    /// Already-uploaded source document IDs, at most ten.
    #[serde(default)]
    #[schemars(with = "Vec<String>", length(max = 10))]
    pub document_ids: Vec<DocumentId>,
    /// Relevant activity-category IDs.
    #[serde(default)]
    #[schemars(with = "Vec<String>")]
    pub activity_category_ids: Vec<ActivityCategoryId>,
    /// Relevant reporting-period IDs.
    #[serde(default)]
    #[schemars(with = "Vec<String>")]
    pub reporting_period_ids: Vec<ReportingPeriodId>,
    /// Optional context.
    pub context: Option<String>,
    /// Optional request item ID.
    #[schemars(with = "Option<String>")]
    pub request_item_id: Option<Uuid>,
}
#[allow(clippy::option_option)] // PATCH must distinguish an omitted field from explicit null.
fn present<'de, D, T>(deserializer: D) -> std::result::Result<Option<Option<T>>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    Option::<T>::deserialize(deserializer).map(Some)
}
/// Partial import update. Omitted fields are left unchanged; null clears them.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ImportUpdate {
    /// Replace or clear activity-category IDs.
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    #[schemars(with = "Option<Vec<String>>")]
    pub activity_category_ids: Option<Option<Vec<ActivityCategoryId>>>,
    /// Replace or clear reporting-period IDs.
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    #[schemars(with = "Option<Vec<String>>")]
    pub reporting_period_ids: Option<Option<Vec<ReportingPeriodId>>>,
    /// Replace or clear context.
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    #[schemars(with = "Option<String>")]
    pub context: Option<Option<String>>,
}
/// A source file attached to an import.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct ImportFile {
    /// Source document ID.
    #[schemars(with = "String")]
    pub document_id: DocumentId,
    /// Filename.
    pub file_name: String,
    /// Media type, when known.
    pub mimetype: Option<String>,
    /// File size, when known.
    pub content_length: Option<u64>,
    /// Processing state.
    pub processing_status: ImportFileStatus,
}
/// Shared import counters.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct ImportCounts {
    /// Total files.
    pub count_file_total: i64,
    /// Ready files.
    pub count_file_ready: i64,
    /// Failed files.
    pub count_file_failed: i64,
    /// Completed files.
    pub count_file_completed: i64,
    /// Imported measurements.
    pub count_measurements_imported: Option<i64>,
    /// Total measurements.
    pub count_measurements_total: Option<i64>,
}
/// Import record returned on create, read, and update.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct Import {
    /// Import ID.
    #[schemars(with = "String")]
    pub id: ImportId,
    /// Factor mapping mode.
    pub factor_mapping: FactorMapping,
    /// Processing stage.
    pub stage: ImportStage,
    /// Creation timestamp.
    #[schemars(schema_with = "crate::temporal_schema::timestamp")]
    pub created_at: Timestamp,
    /// Creator ID, if available.
    #[schemars(with = "Option<String>")]
    pub created_by_user_id: Option<UserId>,
    /// Creator name.
    pub created_by_user_full_name: Option<String>,
    /// Optional context.
    pub context: Option<String>,
    /// Selected categories.
    #[schemars(with = "Vec<String>")]
    pub activity_category_ids: Vec<ActivityCategoryId>,
    /// Selected reporting periods.
    #[schemars(with = "Vec<String>")]
    pub reporting_period_ids: Vec<ReportingPeriodId>,
    /// Selected sheet.
    pub selected_sheet_name: Option<String>,
    /// Selected range.
    pub selected_range: Option<String>,
    /// Attached files.
    pub files: Vec<ImportFile>,
    /// Processing counters.
    #[serde(flatten)]
    pub counts: ImportCounts,
}
/// Import summary in a paginated list.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct ImportSummary {
    /// Import ID.
    #[schemars(with = "String")]
    pub id: ImportId,
    /// Factor mapping mode.
    pub factor_mapping: FactorMapping,
    /// Processing stage.
    pub stage: ImportStage,
    /// Selected categories.
    #[schemars(with = "Vec<String>")]
    pub activity_category_ids: Vec<ActivityCategoryId>,
    /// Selected reporting periods.
    #[schemars(with = "Vec<String>")]
    pub reporting_period_ids: Vec<ReportingPeriodId>,
    /// Whether source can be downloaded.
    pub can_download: bool,
    /// Primary document, if any.
    #[schemars(with = "Option<String>")]
    pub document_id: Option<DocumentId>,
    /// Creation timestamp.
    #[schemars(schema_with = "crate::temporal_schema::timestamp")]
    pub created_at: Timestamp,
    /// Creator ID, if available.
    #[schemars(with = "Option<String>")]
    pub created_by_user_id: Option<UserId>,
    /// Creator name.
    pub created_by_user_full_name: Option<String>,
    /// Processing counters.
    #[serde(flatten)]
    pub counts: ImportCounts,
}
/// A page of imports.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct ImportsPage {
    /// Total imports.
    pub total: u64,
    /// Current page.
    pub page: u64,
    /// Page size.
    pub limit: u64,
    /// Import summaries.
    pub items: Vec<ImportSummary>,
}
/// Processing metrics for one import file.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct FileProcessingMetrics {
    /// Source document ID.
    #[schemars(with = "String")]
    pub document_id: DocumentId,
    /// Filename.
    pub file_name: String,
    /// Current stage.
    pub stage: ImportStage,
    /// Expected measurements.
    pub count_measurements_expected: i64,
    /// Failed measurements.
    pub count_measurements_failed: i64,
    /// Processed measurements.
    pub count_measurements_done: i64,
    /// Elapsed seconds.
    pub time_elapsed_in_seconds: i64,
    /// Estimated remaining seconds.
    pub time_remaining_in_seconds: i64,
    /// Progress, if available.
    pub progress: Option<i64>,
}
/// Current import status.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct ImportStatus {
    /// Import ID.
    #[schemars(with = "String")]
    pub id: ImportId,
    /// Current stage.
    pub stage: ImportStage,
    /// Expected measurements.
    pub count_measurements_expected: i64,
    /// Failed measurements.
    pub count_measurements_failed: i64,
    /// Processed measurements.
    pub count_measurements_done: i64,
    /// Elapsed seconds.
    pub time_elapsed_in_seconds: i64,
    /// Estimated remaining seconds.
    pub time_remaining_in_seconds: i64,
    /// Progress, if available.
    pub progress: Option<i64>,
    /// Total files.
    pub count_file_total: i64,
    /// Ready files.
    pub count_file_ready: i64,
    /// Failed files.
    pub count_file_failed: i64,
    /// Completed files.
    pub count_file_completed: i64,
    /// Per-file metrics.
    pub files: Vec<FileProcessingMetrics>,
}
/// Row selection mode for finalizing an import.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ImportRowSelectionMode {
    Ids,
    All,
}
/// Rows to include when finalizing an import.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ImportRowSelection {
    /// Selection mode.
    pub mode: ImportRowSelectionMode,
    /// Specific measurement IDs, when applicable.
    #[schemars(with = "Option<Vec<String>>")]
    pub measurement_ids: Option<Vec<crate::ids::InventoryLineId>>,
}
/// Options for finalizing an import.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ImportFinalize {
    /// Attach the import file to created entries.
    #[serde(default)]
    pub attach_import_file: bool,
    /// Optional row selection.
    pub selection: Option<ImportRowSelection>,
}
/// Existing measurements to link to an import.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ImportLinkMeasurements {
    /// Measurement IDs to link; at least one is required.
    #[schemars(with = "Vec<String>", length(min = 1))]
    pub measurement_ids: Vec<crate::ids::InventoryLineId>,
    /// Optional source document ID.
    #[schemars(with = "Option<String>")]
    pub document_id: Option<DocumentId>,
}
/// Message returned when measurements are linked.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct ImportMessage {
    /// Platform message.
    pub msg: String,
}
mod requests {
    use super::{
        IMPORTS, Import, ImportCreate, ImportId, ImportStatus, ImportUpdate, ImportsPage, Method,
        RequestSpec,
    };
    pub(super) fn list(page: u64, limit: u64, order: Option<&str>) -> RequestSpec<(), ImportsPage> {
        let mut q = vec![
            ("page".into(), page.to_string()),
            ("limit".into(), limit.to_string()),
        ];
        if let Some(order) = order {
            q.push(("order".into(), order.into()));
        }
        RequestSpec::new(Method::GET, IMPORTS, Some(q), None)
    }
    pub(super) fn get(id: ImportId) -> RequestSpec<(), Import> {
        RequestSpec::new(Method::GET, format!("{IMPORTS}/{id}"), None, None)
    }
    pub(super) fn status(id: ImportId) -> RequestSpec<(), ImportStatus> {
        RequestSpec::new(Method::GET, format!("{IMPORTS}/{id}/status"), None, None)
    }
    pub(super) fn create(input: &ImportCreate) -> RequestSpec<&ImportCreate, Import> {
        RequestSpec::new(Method::POST, IMPORTS, None, Some(input))
    }
    pub(super) fn update(id: ImportId, input: &ImportUpdate) -> RequestSpec<&ImportUpdate, Import> {
        RequestSpec::new(Method::PATCH, format!("{IMPORTS}/{id}"), None, Some(input))
    }
}
/// Company-scoped import operations.
#[derive(Clone, Copy)]
pub struct Imports<'a> {
    core: &'a ClientCore,
}
impl Imports<'_> {
    /// List one page of imports.
    /// # Errors
    /// Returns an error for invalid pagination or a failed request.
    pub async fn list(&self, page: u64, limit: u64, order: Option<&str>) -> Result<ImportsPage> {
        if page == 0 || !(1..=250).contains(&limit) {
            return Err(Error::InvalidInput {
                message: "page must be positive and limit must be between 1 and 250".into(),
            });
        }
        self.core.execute(requests::list(page, limit, order)).await
    }
    /// Read an import.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn get(&self, id: ImportId) -> Result<Import> {
        self.core.execute(requests::get(id)).await
    }
    /// Read import status.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn status(&self, id: ImportId) -> Result<ImportStatus> {
        self.core.execute(requests::status(id)).await
    }
    /// Create an import.
    /// # Errors
    /// Returns an error for too many documents or a failed request.
    pub async fn create(&self, input: &ImportCreate) -> Result<Import> {
        if input.document_ids.len() > 10 {
            return Err(Error::InvalidInput {
                message: "at most 10 source documents are accepted".into(),
            });
        }
        self.core.execute(requests::create(input)).await
    }
    /// Partially update an import.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn update(&self, id: ImportId, input: &ImportUpdate) -> Result<Import> {
        self.core.execute(requests::update(id, input)).await
    }
    /// Create draft entries for an import.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn create_draft(&self, id: ImportId) -> Result<()> {
        self.core
            .execute(RequestSpec::<(), ()>::new(
                Method::POST,
                format!("/api/imports/v1/imports/{id}/create-draft"),
                None,
                None,
            ))
            .await
    }
    /// Link existing measurements to an import.
    /// # Errors
    /// Returns an error for an empty selection or a failed request.
    pub async fn link_measurements(
        &self,
        id: ImportId,
        input: &ImportLinkMeasurements,
    ) -> Result<ImportMessage> {
        if input.measurement_ids.is_empty() {
            return Err(Error::InvalidInput {
                message: "at least one measurement ID is required".into(),
            });
        }
        self.core
            .execute(RequestSpec::new(
                Method::POST,
                format!("/api/imports/v1/imports/{id}/link-measurements"),
                None,
                Some(input),
            ))
            .await
    }
    /// Finalize an import with optional selection settings.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn finalize(&self, id: ImportId, input: &ImportFinalize) -> Result<()> {
        self.core
            .execute(RequestSpec::new(
                Method::POST,
                format!("/api/imports/v1/imports/{id}/finalize"),
                None,
                Some(input),
            ))
            .await
    }
}
impl Client<CompanyScoped> {
    /// Access imports.
    #[must_use]
    pub fn imports(&self) -> Imports<'_> {
        Imports { core: self.core() }
    }
}
#[cfg(test)]
mod tests;
