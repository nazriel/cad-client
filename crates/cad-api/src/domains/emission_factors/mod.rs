//! Emission-factor catalog, keyword, and attribute lookups.
mod catalog;
use crate::{
    Client, CompanyScoped, Result,
    client::ClientCore,
    ids::{ActivityCategoryId, DatasetVersionId, EmissionFactorId},
    protocol::RequestSpec,
};
pub use catalog::*;
use reqwest::Method;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// A publisher of emission-factor datasets.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct Publisher {
    #[schemars(with = "String")]
    pub id: crate::ids::PublisherId,
    pub name: String,
    pub short_name: String,
    pub long_name: String,
}

/// A publication associated with an emission-factor dataset.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct Publication {
    #[schemars(with = "String")]
    pub id: crate::ids::PublicationId,
    pub name: String,
    pub url: Option<String>,
    #[schemars(schema_with = "nullable_date")]
    pub published_on: Option<jiff::civil::Date>,
    #[schemars(with = "String")]
    pub publisher_id: crate::ids::PublisherId,
}

fn nullable_date(_: &mut schemars::SchemaGenerator) -> schemars::Schema {
    schemars::json_schema!({"type": ["string", "null"], "format": "date"})
}

fn publishers_request() -> RequestSpec<(), Vec<Publisher>> {
    RequestSpec::new(
        Method::GET,
        "/api/emission-factors/v1/publishers",
        None,
        None,
    )
}

fn publications_request(version: Option<DatasetVersionId>) -> RequestSpec<(), Vec<Publication>> {
    let query = version.map(|id| vec![("datasetVersionId_equals".into(), id.to_string())]);
    RequestSpec::new(
        Method::GET,
        "/api/emission-factors/v1/publications",
        query,
        None,
    )
}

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
    /// Similarity score, when returned for a similarity search.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub similarity: Option<f64>,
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
fn connected_factors_request(
    page: u32,
    limit: u32,
    order: Option<&str>,
    similarity: Option<&str>,
) -> RequestSpec<(), ConnectedFactorPage> {
    let mut query = vec![
        ("page".into(), page.to_string()),
        ("limit".into(), limit.to_string()),
    ];
    if let Some(value) = order {
        query.push(("order".into(), value.into()));
    }
    if let Some(value) = similarity {
        query.push(("embedding_vectorSimilarity".into(), value.into()));
    }
    RequestSpec::new(
        Method::GET,
        "/api/emission-factors/v2/emission-factors",
        Some(query),
        None,
    )
}
fn datasets_request() -> RequestSpec<(), Vec<Dataset>> {
    RequestSpec::new(Method::GET, "/api/emission-factors/v2/datasets", None, None)
}
fn dataset_versions_request() -> RequestSpec<(), Vec<DatasetVersion>> {
    RequestSpec::new(
        Method::GET,
        "/api/emission-factors/v1/dataset-versions",
        None,
        None,
    )
}
fn units_request(
    category: ActivityCategoryId,
    keyword: Option<&str>,
    attribute: Option<&str>,
    version: Option<DatasetVersionId>,
) -> RequestSpec<(), Vec<crate::domains::units::Unit>> {
    let mut query = vec![("activityCategoryId_equals".into(), category.to_string())];
    if let Some(value) = keyword {
        query.push(("keyword_equals".into(), value.into()));
    }
    if let Some(value) = attribute {
        query.push(("attribute_equals".into(), value.into()));
    }
    if let Some(value) = version {
        query.push(("datasetVersionId_equals".into(), value.to_string()));
    }
    RequestSpec::new(
        Method::GET,
        "/api/emission-factors/v2/units",
        Some(query),
        None,
    )
}
fn factor_request(id: EmissionFactorId) -> RequestSpec<(), EmissionFactor> {
    RequestSpec::new(
        Method::GET,
        format!("/api/emission-factors/v2/emission-factors/{id}"),
        None,
        None,
    )
}
fn factor_values_request(
    id: EmissionFactorId,
    version: Option<DatasetVersionId>,
) -> RequestSpec<(), Vec<EmissionFactorValue>> {
    let path = match version {
        Some(version) => format!(
            "/api/emission-factors/v2/dataset-versions/{version}/emission-factors/{id}/emission-factor-values"
        ),
        None => format!("/api/emission-factors/v2/emission-factors/{id}/emission-factor-values"),
    };
    RequestSpec::new(Method::GET, path, None, None)
}
fn similarity_request(
    version: DatasetVersionId,
    search: &str,
    page: u32,
    limit: u32,
) -> RequestSpec<(), FactorPage> {
    RequestSpec::new(
        Method::GET,
        "/api/emission-factors/v1/emission-factors",
        Some(vec![
            ("embedding_vectorSimilarity".into(), search.into()),
            ("page".into(), page.to_string()),
            ("limit".into(), limit.to_string()),
            ("order".into(), "similarity_desc".into()),
            ("datasetVersionId_equals".into(), version.to_string()),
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
    /// List factors across connected dataset versions.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn connected_factors(
        &self,
        page: u32,
        limit: u32,
        order: Option<&str>,
    ) -> Result<ConnectedFactorPage> {
        self.core
            .execute(connected_factors_request(page, limit, order, None))
            .await
    }
    /// Search factors across connected datasets by semantic similarity.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn search_connected_factors(
        &self,
        search: &str,
        page: u32,
        limit: u32,
        order: Option<&str>,
    ) -> Result<ConnectedFactorPage> {
        self.core
            .execute(connected_factors_request(
                page,
                limit,
                Some(order.unwrap_or("similarity_desc")),
                Some(search),
            ))
            .await
    }
    /// List datasets available to the company.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn datasets(&self) -> Result<Vec<Dataset>> {
        self.core.execute(datasets_request()).await
    }
    /// List emission-factor publishers.
    ///
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn publishers(&self) -> Result<Vec<Publisher>> {
        self.core.execute(publishers_request()).await
    }

    /// List publications, optionally filtered by dataset version.
    ///
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn publications(
        &self,
        version: Option<DatasetVersionId>,
    ) -> Result<Vec<Publication>> {
        self.core.execute(publications_request(version)).await
    }

    /// List dataset versions.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn dataset_versions(&self) -> Result<Vec<DatasetVersion>> {
        self.core.execute(dataset_versions_request()).await
    }
    /// List units available for an activity category and factor selection.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn units(
        &self,
        category: ActivityCategoryId,
        keyword: Option<&str>,
        attribute: Option<&str>,
        version: Option<DatasetVersionId>,
    ) -> Result<Vec<crate::domains::units::Unit>> {
        self.core
            .execute(units_request(category, keyword, attribute, version))
            .await
    }
    /// Read a factor's base data.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn get(&self, id: EmissionFactorId) -> Result<EmissionFactor> {
        self.core.execute(factor_request(id)).await
    }
    /// Read factor values, optionally for a specific dataset version.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn values(
        &self,
        id: EmissionFactorId,
        version: Option<DatasetVersionId>,
    ) -> Result<Vec<EmissionFactorValue>> {
        self.core.execute(factor_values_request(id, version)).await
    }
    /// Search factors in a dataset version by semantic similarity using the deprecated v1 endpoint.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn search_similar(
        &self,
        version: DatasetVersionId,
        search: &str,
        page: u32,
        limit: u32,
    ) -> Result<FactorPage> {
        self.core
            .execute(similarity_request(version, search, page, limit))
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
