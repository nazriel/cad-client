//! Import previews, validation and AI extraction.
use crate::{
    Client, CompanyScoped, Error, Result,
    client::ClientCore,
    domains::activities::activity_categories::ActivityCategoryType,
    ids::{DocumentId, ImportId, InventoryLineId},
    protocol::RequestSpec,
};
use reqwest::Method;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use uuid::Uuid;
/// Formula selected for a mapped row.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum FormulaType {
    Single,
    LoadDistanceCount,
    LoadLocationCount,
    DistanceCount,
    LocationCount,
    AmountAmortization,
}
/// Presentation state of a mapped cell.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum MappedCellState {
    Required,
    Optional,
    NotApplicable,
}
/// A transformed preview cell.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct MappedCell {
    /// Cell value, as supplied by the platform.
    pub data: Value,
    /// Cell presentation state.
    pub cell_state: MappedCellState,
}
/// A mapped preview row.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct MappedRow {
    /// Resolved formula.
    pub formula_type: FormulaType,
    /// Cells by column name.
    pub cells: BTreeMap<String, MappedCell>,
}
/// A page of mapped preview data.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct MappedPreview {
    /// Preview rows.
    pub rows: Vec<MappedRow>,
    /// Total rows.
    pub total: i64,
    /// Column names.
    pub columns: Vec<String>,
    /// Data types by column.
    pub data_types: BTreeMap<String, String>,
}
/// Original spreadsheet preview data.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct OriginalPreview {
    /// Selected spreadsheet range.
    pub range: String,
    /// Headers.
    pub headers: Vec<String>,
    /// First preview rows.
    pub preview_rows_head: Vec<BTreeMap<String, Value>>,
    /// Last preview rows.
    pub preview_rows_tail: Vec<BTreeMap<String, Value>>,
    /// Total rows.
    pub total: i64,
    /// Data types by column.
    pub data_types: BTreeMap<String, String>,
}
/// Validation errors by column and original value.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct ValidationIssues {
    /// Grouped validation errors.
    #[serde(default)]
    pub issues: BTreeMap<String, BTreeMap<String, String>>,
}
/// A link between an AI entry, measurement and document.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct AiEntryMeasurement {
    /// Entry ID, if available.
    #[schemars(with = "Option<String>")]
    pub entry_id: Option<Uuid>,
    /// Measurement ID.
    #[schemars(with = "String")]
    pub measurement_id: InventoryLineId,
    /// Document ID.
    #[schemars(with = "String")]
    pub document_id: DocumentId,
}
/// An AI extraction bounding box.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct AiBoundingBox {
    /// Left coordinate.
    pub left: f64,
    /// Top coordinate.
    pub top: f64,
    /// Width.
    pub width: f64,
    /// Height.
    pub height: f64,
    /// Box identifier.
    pub id: i64,
    /// Page number.
    pub page: i64,
}
/// An AI extraction annotation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct AiAnnotation {
    /// Entry ID.
    #[schemars(with = "String")]
    pub entry_id: Uuid,
    /// Bounding boxes.
    pub bounding_boxes: Vec<AiBoundingBox>,
    /// Field name.
    pub field_name: String,
    /// Confidence between zero and one.
    pub confidence: f64,
    /// Explanation.
    pub reason: String,
}
/// AI-extracted records and annotations.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct AiExtraction {
    /// Extraction ID.
    #[schemars(with = "String")]
    pub id: Uuid,
    /// Activity category type.
    pub activity_category_type: ActivityCategoryType,
    /// Extracted records with platform-defined fields.
    pub records: Vec<BTreeMap<String, Value>>,
    /// Extraction annotations.
    pub annotations: Vec<AiAnnotation>,
    /// Source document, when available.
    #[schemars(with = "Option<String>")]
    pub document_id: Option<DocumentId>,
}
/// Company-scoped import preview and AI extraction operations.
#[derive(Clone, Copy)]
pub struct ImportPreview<'a> {
    core: &'a ClientCore,
}
impl ImportPreview<'_> {
    /// Read original preview data.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn original(&self, id: ImportId) -> Result<OriginalPreview> {
        self.core
            .execute(RequestSpec::<(), OriginalPreview>::new(
                Method::GET,
                format!("/api/imports/v1/imports/{id}/original-preview"),
                None,
                None,
            ))
            .await
    }
    /// Read one page of mapped preview data.
    /// # Errors
    /// Returns an error for invalid pagination or a failed request.
    pub async fn mapped(&self, id: ImportId, page: u64, limit: u64) -> Result<MappedPreview> {
        if page == 0 || !(1..=250).contains(&limit) {
            return Err(Error::InvalidInput {
                message: "page must be positive and limit must be between 1 and 250".into(),
            });
        }
        self.core
            .execute(RequestSpec::<(), MappedPreview>::new(
                Method::GET,
                format!("/api/imports/v1/imports/{id}/mapped-preview"),
                Some(vec![
                    ("page".into(), page.to_string()),
                    ("limit".into(), limit.to_string()),
                ]),
                None,
            ))
            .await
    }
    /// Read validation issues.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn validation_issues(&self, id: ImportId) -> Result<ValidationIssues> {
        self.core
            .execute(RequestSpec::<(), ValidationIssues>::new(
                Method::GET,
                format!("/api/imports/v1/imports/{id}/validation-issues"),
                None,
                None,
            ))
            .await
    }
    /// Read AI extraction results, optionally for a specific document.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn ai_extraction(
        &self,
        id: ImportId,
        document: Option<DocumentId>,
    ) -> Result<AiExtraction> {
        self.core
            .execute(RequestSpec::<(), AiExtraction>::new(
                Method::GET,
                format!("/api/imports/v1/imports/{id}/ai-extraction"),
                document.map(|value| vec![("documentId".into(), value.to_string())]),
                None,
            ))
            .await
    }
    /// List AI entry-to-measurement links.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn ai_entry_measurements(&self, id: ImportId) -> Result<Vec<AiEntryMeasurement>> {
        self.core
            .execute(RequestSpec::<(), Vec<AiEntryMeasurement>>::new(
                Method::GET,
                format!("/api/imports/v1/imports/{id}/ai-entry-measurements"),
                None,
                None,
            ))
            .await
    }
    /// Initialize AI extraction.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn initialize_ai(&self, id: ImportId) -> Result<()> {
        self.core
            .execute(RequestSpec::<(), ()>::new(
                Method::POST,
                format!("/api/imports/v1/imports/{id}/ai-extraction/init"),
                None,
                None,
            ))
            .await
    }
}
impl Client<CompanyScoped> {
    /// Access previews and AI extraction.
    #[must_use]
    pub fn import_preview(&self) -> ImportPreview<'_> {
        ImportPreview { core: self.core() }
    }
}
