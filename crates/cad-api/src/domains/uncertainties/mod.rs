//! Company uncertainty classifications.
use crate::{
    Client, CompanyScoped, Result, client::ClientCore, ids::UncertaintyId, protocol::RequestSpec,
};
use reqwest::Method;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Platform model type associated with an uncertainty.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ModelType {
    Measurement,
    ReportingPeriod,
    BusinessMetricValue,
    EmissionCache,
    EmissionFactor,
    EmissionFactorValue,
    RequestItem,
    TargetSet,
    Manipulation,
}
/// An uncertainty classification and its percentage bounds.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct Uncertainty {
    /// Classification ID.
    #[schemars(with = "String")]
    pub id: UncertaintyId,
    /// Display name.
    pub name: String,
    /// Lower percentage bound.
    pub lower_bound_percentage: i64,
    /// Upper percentage bound.
    pub upper_bound_percentage: i64,
    /// Logarithmic squared geometric standard deviation.
    pub ln_sq_gsd: f64,
    /// Field to which the classification applies.
    pub field: String,
    /// Model to which the classification applies.
    pub model_type: ModelType,
}
mod requests {
    use super::{Method, RequestSpec, Uncertainty};
    pub(super) fn list() -> RequestSpec<(), Vec<Uncertainty>> {
        RequestSpec::new(
            Method::GET,
            "/api/uncertainties/v1/uncertainties",
            None,
            None,
        )
    }
}
/// Company-scoped uncertainty operations.
#[derive(Clone, Copy)]
pub struct Uncertainties<'a> {
    core: &'a ClientCore,
}
impl Uncertainties<'_> {
    /// List uncertainty classifications.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn list(&self) -> Result<Vec<Uncertainty>> {
        self.core.execute(requests::list()).await
    }
}
impl Client<CompanyScoped> {
    /// Access uncertainty classifications.
    #[must_use]
    pub fn uncertainties(&self) -> Uncertainties<'_> {
        Uncertainties { core: self.core() }
    }
}
#[cfg(test)]
mod tests;
