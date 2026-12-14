//! Import column mappings.
use crate::{
    Client, CompanyScoped, Error, Result, client::ClientCore, ids::ImportId, protocol::RequestSpec,
};
use reqwest::Method;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
/// Type of value mapping associated with an import column.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ValueMappingType {
    AcKeywordAttributeUnit,
    ActivityCategory,
    EmissionFactorFingerprint,
    FormulaTermUnit,
    Option,
    OrganizationalUnit,
    ReportingPeriod,
    TradedFromOrganizationalUnit,
    TransportMode,
    TripType,
    Unit,
    VolumeUncertainty,
}
/// A source-to-platform column mapping.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct ColumnMapping {
    /// Original source column name.
    pub original_column_name: String,
    /// Mapped platform column, if set.
    pub mapped_column_name: Option<String>,
    /// Value mapping type, if set.
    pub value_mapping_type: Option<ValueMappingType>,
}
/// Column mappings to replace.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ColumnMappingsInput {
    /// Non-empty list of mappings.
    #[schemars(length(min = 1))]
    pub column_mappings: Vec<ColumnMapping>,
}
/// An available destination column.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct AvailableColumn {
    /// Column name.
    pub name: String,
    /// Whether required.
    pub required: bool,
}
/// Available destination columns.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct AvailableColumns {
    /// Available columns.
    pub columns: Vec<AvailableColumn>,
}
/// Company-scoped column mapping operations.
#[derive(Clone, Copy)]
pub struct ImportColumns<'a> {
    core: &'a ClientCore,
}
impl ImportColumns<'_> {
    /// List column mappings.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn list(&self, id: ImportId) -> Result<Vec<ColumnMapping>> {
        self.core
            .execute(RequestSpec::<(), Vec<ColumnMapping>>::new(
                Method::GET,
                format!("/api/imports/v1/imports/{id}/column-mappings"),
                None,
                None,
            ))
            .await
    }
    /// List available destination columns.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn available(&self, id: ImportId) -> Result<AvailableColumns> {
        self.core
            .execute(RequestSpec::<(), AvailableColumns>::new(
                Method::GET,
                format!("/api/imports/v1/imports/{id}/column-mappings/available-columns"),
                None,
                None,
            ))
            .await
    }
    /// Update mappings.
    /// # Errors
    /// Returns an error for an empty list or a failed request.
    pub async fn update(
        &self,
        id: ImportId,
        input: &ColumnMappingsInput,
    ) -> Result<Vec<ColumnMapping>> {
        if input.column_mappings.is_empty() {
            return Err(Error::InvalidInput {
                message: "at least one column mapping is required".into(),
            });
        }
        self.core
            .execute(RequestSpec::new(
                Method::POST,
                format!("/api/imports/v1/imports/{id}/column-mappings"),
                None,
                Some(input),
            ))
            .await
    }
    /// Initialize mappings.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn initialize(&self, id: ImportId) -> Result<()> {
        self.core
            .execute(RequestSpec::<(), ()>::new(
                Method::POST,
                format!("/api/imports/v1/imports/{id}/column-mappings/init"),
                None,
                None,
            ))
            .await
    }
}
impl Client<CompanyScoped> {
    /// Access column mapping operations.
    #[must_use]
    pub fn import_columns(&self) -> ImportColumns<'_> {
        ImportColumns { core: self.core() }
    }
}
