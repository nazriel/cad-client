//! Import value mappings.
use super::ValueMappingType;
use crate::{
    Client, CompanyScoped, Result,
    client::ClientCore,
    ids::{ImportId, ImportValueMappingId},
    protocol::RequestSpec,
};
use reqwest::Method;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
/// Source of a value mapping.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ValueMappingSource {
    User,
    Ai,
}
/// An emission-factor fingerprint mapping.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct EmissionFactorFingerprintMapping {
    /// Emission-factor ID.
    #[schemars(with = "String")]
    pub emission_factor_id: Uuid,
    /// Dataset ID.
    #[schemars(with = "String")]
    pub dataset_id: Uuid,
    /// Dataset-version ID.
    #[schemars(with = "String")]
    pub dataset_version_id: Uuid,
}
/// One mapped value.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(untagged)]
pub enum MappedValue {
    /// Text value.
    Text(String),
    /// Emission-factor reference.
    Fingerprint(EmissionFactorFingerprintMapping),
}
/// An import value mapping.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct ValueMapping {
    /// Mapping ID.
    #[schemars(with = "String")]
    pub id: ImportValueMappingId,
    /// Mapping type.
    #[serde(rename = "type")]
    pub mapping_type: ValueMappingType,
    /// Source keys.
    pub keys: Vec<Option<String>>,
    /// Mapped values.
    #[serde(default)]
    pub values: Vec<Option<MappedValue>>,
    /// Source, if supplied.
    pub source: Option<ValueMappingSource>,
}
/// Values to update for an existing mapping.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ValueMappingUpdate {
    /// Existing mapping ID.
    #[schemars(with = "String")]
    pub id: ImportValueMappingId,
    /// Replacement values.
    pub values: Vec<Option<MappedValue>>,
}
/// Company-scoped value mapping operations.
#[derive(Clone, Copy)]
pub struct ImportValues<'a> {
    core: &'a ClientCore,
}
impl ImportValues<'_> {
    /// List value mappings.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn list(&self, id: ImportId) -> Result<Vec<ValueMapping>> {
        self.core
            .execute(RequestSpec::<(), Vec<ValueMapping>>::new(
                Method::GET,
                format!("/api/imports/v1/imports/{id}/value-mappings"),
                None,
                None,
            ))
            .await
    }
    /// Update mappings.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn update(
        &self,
        id: ImportId,
        input: &[ValueMappingUpdate],
    ) -> Result<Vec<ValueMapping>> {
        self.core
            .execute(RequestSpec::new(
                Method::PUT,
                format!("/api/imports/v1/imports/{id}/value-mappings"),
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
                format!("/api/imports/v1/imports/{id}/value-mappings/init"),
                None,
                None,
            ))
            .await
    }
    /// Request an AI suggestion for an existing mapping.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn suggest(
        &self,
        id: ImportId,
        mapping: ImportValueMappingId,
    ) -> Result<ValueMapping> {
        self.core
            .execute(RequestSpec::<(), ValueMapping>::new(
                Method::POST,
                format!("/api/imports/v1/imports/{id}/value-mappings/{mapping}/ai-suggest"),
                None,
                None,
            ))
            .await
    }
}
impl Client<CompanyScoped> {
    /// Access value mapping operations.
    #[must_use]
    pub fn import_values(&self) -> ImportValues<'_> {
        ImportValues { core: self.core() }
    }
}
