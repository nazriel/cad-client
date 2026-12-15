//! Emission-factor keyword and attribute lookups.
use crate::{
    Client, CompanyScoped, Result,
    client::ClientCore,
    ids::{ActivityCategoryId, DatasetVersionId},
    protocol::RequestSpec,
};
use reqwest::Method;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The activity trait associated with a keyword.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ActivityTraitType {
    Fuels,
    TransportOps,
    TransportNoOps,
    IndustrialEmissions,
    Electricity,
    HeatAndSteam,
    Waste,
    GoodsByMass,
    GoodsByValue,
    EnergyAndFuelActivities,
    Unknown,
}
/// A keyword available for a dataset version.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct Keyword {
    /// Activity trait.
    pub activity_trait_type: ActivityTraitType,
    /// Dataset version identifier.
    #[schemars(with = "String")]
    pub dataset_version_id: DatasetVersionId,
    /// Keyword text.
    pub keyword: String,
}
/// An attribute available for a keyword.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct Attribute {
    /// Attribute text.
    pub value: String,
    /// Optional group.
    pub group: Option<String>,
}
/// A factor's identifying information in a dataset version.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct FactorSummary {
    /// Factor identifier.
    #[schemars(with = "String")]
    pub id: crate::ids::EmissionFactorId,
    /// Factor keyword.
    pub keyword: Option<String>,
    /// Factor attribute.
    pub attribute: Option<String>,
    /// Factor unit identifier.
    #[schemars(with = "Option<String>")]
    pub unit_id: Option<crate::ids::UnitId>,
}
/// A page of factor summaries.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct FactorPage {
    /// Total number of factors.
    pub count: u64,
    /// Dataset type.
    pub dataset_type: String,
    /// Factor summaries.
    pub emission_factors: Vec<FactorSummary>,
}
fn factors_request(
    version: DatasetVersionId,
    page: u32,
    limit: u32,
) -> RequestSpec<(), FactorPage> {
    RequestSpec::new(
        Method::GET,
        format!("/api/emission-factors/v2/dataset-versions/{version}/emission-factors"),
        Some(vec![
            ("page".into(), page.to_string()),
            ("limit".into(), limit.to_string()),
        ]),
        None,
    )
}
fn keywords_request(category: ActivityCategoryId) -> RequestSpec<(), Vec<Keyword>> {
    RequestSpec::new(
        Method::GET,
        "/api/emission-factors/v2/keywords",
        Some(vec![(
            "activityCategoryId_equals".into(),
            category.to_string(),
        )]),
        None,
    )
}
fn attributes_request(
    category: ActivityCategoryId,
    keyword: Option<&str>,
    version: Option<DatasetVersionId>,
) -> RequestSpec<(), Vec<Attribute>> {
    let mut query = vec![("activityCategoryId_equals".into(), category.to_string())];
    if let Some(value) = keyword {
        query.push(("keyword_equals".into(), value.into()));
    }
    if let Some(value) = version {
        query.push(("datasetVersionId_equals".into(), value.to_string()));
    }
    RequestSpec::new(
        Method::GET,
        "/api/emission-factors/v2/attributes",
        Some(query),
        None,
    )
}
/// Company emission factor lookups.
#[derive(Clone, Copy)]
pub struct EmissionFactors<'a> {
    core: &'a ClientCore,
}
impl EmissionFactors<'_> {
    /// List factor summaries in a dataset version.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn factors(
        &self,
        version: DatasetVersionId,
        page: u32,
        limit: u32,
    ) -> Result<FactorPage> {
        self.core
            .execute(factors_request(version, page, limit))
            .await
    }
    /// List keywords for an activity category.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn keywords(&self, category: ActivityCategoryId) -> Result<Vec<Keyword>> {
        self.core.execute(keywords_request(category)).await
    }
    /// List attributes for an activity category, optionally filtering by keyword and dataset version.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn attributes(
        &self,
        category: ActivityCategoryId,
        keyword: Option<&str>,
        version: Option<DatasetVersionId>,
    ) -> Result<Vec<Attribute>> {
        self.core
            .execute(attributes_request(category, keyword, version))
            .await
    }
}
impl Client<CompanyScoped> {
    /// Access emission factor lookups.
    #[must_use]
    pub fn emission_factors(&self) -> EmissionFactors<'_> {
        EmissionFactors { core: self.core() }
    }
}
#[cfg(test)]
mod tests;
