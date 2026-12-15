//! Spreadsheet sheet mappings within an import.
use crate::{
    Client, CompanyScoped, Result,
    client::ClientCore,
    ids::{ImportId, ImportSheetMappingId},
    protocol::RequestSpec,
};
use reqwest::Method;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
/// A sheet mapping returned by the import API.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct SheetMapping {
    /// Sheet mapping ID.
    #[schemars(with = "String")]
    pub id: ImportSheetMappingId,
    /// Parent import ID.
    #[schemars(with = "String")]
    pub import_id: ImportId,
    /// Whether selected.
    pub is_used: bool,
    /// Sheet name.
    pub sheet_name: String,
    /// Selected range, if any.
    pub range: Option<String>,
    /// Maximum range, if known.
    pub max_range: Option<String>,
}
/// A selected sheet range.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SheetRangeInput {
    /// Spreadsheet range.
    pub range: String,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ActivateInput {
    sheet_mapping_id: ImportSheetMappingId,
}
/// Company-scoped sheet mapping operations.
#[derive(Clone, Copy)]
pub struct ImportSheets<'a> {
    core: &'a ClientCore,
}
impl ImportSheets<'_> {
    /// List sheet mappings of an import.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn list(&self, id: ImportId) -> Result<Vec<SheetMapping>> {
        self.core
            .execute(RequestSpec::<(), Vec<SheetMapping>>::new(
                Method::GET,
                format!("/api/imports/v1/imports/{id}/sheet-mappings"),
                None,
                None,
            ))
            .await
    }
    /// Activate a sheet mapping.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn activate(
        &self,
        id: ImportId,
        sheet: ImportSheetMappingId,
    ) -> Result<SheetMapping> {
        self.core
            .execute(RequestSpec::new(
                Method::POST,
                format!("/api/imports/v1/imports/{id}/sheet-mappings/activate"),
                None,
                Some(ActivateInput {
                    sheet_mapping_id: sheet,
                }),
            ))
            .await
    }
    /// Update a sheet's selected range.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn update_range(
        &self,
        id: ImportId,
        sheet: ImportSheetMappingId,
        input: &SheetRangeInput,
    ) -> Result<SheetMapping> {
        self.core
            .execute(RequestSpec::new(
                Method::PATCH,
                format!("/api/imports/v1/imports/{id}/sheet-mapping/{sheet}"),
                None,
                Some(input),
            ))
            .await
    }
}
impl Client<CompanyScoped> {
    /// Access sheet mapping operations.
    #[must_use]
    pub fn import_sheets(&self) -> ImportSheets<'_> {
        ImportSheets { core: self.core() }
    }
}
