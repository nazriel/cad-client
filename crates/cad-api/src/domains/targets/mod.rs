//! Company target-set and target operations.
use crate::{
    Client, CompanyScoped, Error, Result,
    client::ClientCore,
    ids::{ReportingPeriodId, TargetId, TargetSetId},
    protocol::RequestSpec,
};
use reqwest::Method;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

const SETS_V2: &str = "/api/targets/v2/target-sets";
const SETS_V1: &str = "/api/targets/v1/target-sets";
const TARGET_V1: &str = "/api/targets/v1/target";

macro_rules! wire_enum {
    ($(#[$meta:meta])* $name:ident { $($(#[$variant_meta:meta])* $variant:ident => $wire:literal),+ $(,)? }) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
        pub enum $name { $($(#[$variant_meta])* #[serde(rename = $wire)] $variant),+ }
    };
}
wire_enum! { /// Size of the company.
CompanySize { /// Small or medium enterprise.
    Sme => "SME", /// Other enterprise.
    NonSme => "NON_SME" } }
wire_enum! { /// Method used to establish a target.
TargetType { /// Science-based target.
    ScienceBased => "SCIENCE_BASED", /// Custom target.
    Custom => "CUSTOM" } }
wire_enum! { /// Target time horizon.
TargetTerm { /// Near-term horizon.
    NearTerm => "NEAR_TERM", /// Long-term horizon.
    LongTerm => "LONG_TERM" } }
wire_enum! { /// Metric used to express a target.
TargetMetric { /// Annual percentage reduction.
    PercentReductionPerYear => "PERCENT_REDUCTION_PER_YEAR", /// Percentage reduction by target year.
    PercentReductionByTargetYear => "PERCENT_REDUCTION_BY_TARGET_YEAR", /// Emissions in the target year.
    Tco2eInTargetYear => "TCO2E_IN_TARGET_YEAR", /// Annual emissions reduction.
    Tco2eReductionPerYear => "TCO2E_REDUCTION_PER_YEAR", /// Emissions reduction by target year.
    Tco2eReductionByTargetYear => "TCO2E_REDUCTION_BY_TARGET_YEAR" } }

/// The selected company's target set and calculated totals.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct TargetSet {
    /// Server-assigned set ID.
    #[schemars(with = "String")]
    pub id: TargetSetId,
    /// Company size, when configured.
    pub company_size: Option<CompanySize>,
    /// Target method, when configured.
    pub target_type: Option<TargetType>,
    /// Target horizon, when configured.
    pub target_term: Option<TargetTerm>,
    /// Base reporting period, when configured.
    #[schemars(with = "Option<String>")]
    pub reporting_period_id: Option<ReportingPeriodId>,
    /// Target year, when configured.
    pub target_year: Option<i64>,
    /// Non-negative ordering position.
    pub position: u64,
    /// Calculated base year.
    pub base_year: Option<i64>,
    /// Calculated base-year emissions.
    pub base_year_total_emissions: Option<f64>,
    /// Calculated target-year emissions.
    pub target_year_total_emissions: Option<f64>,
    /// Calculated reduction percentage.
    pub reduction_percentage: Option<f64>,
}
/// Fields accepted when updating a target set; the server owns its ID.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TargetSetInput {
    /// Company size.
    pub company_size: Option<CompanySize>,
    /// Target method.
    pub target_type: Option<TargetType>,
    /// Target horizon.
    pub target_term: Option<TargetTerm>,
    /// Base reporting period.
    #[schemars(with = "Option<String>")]
    pub reporting_period_id: Option<ReportingPeriodId>,
    /// Target year.
    pub target_year: Option<i64>,
    /// Non-negative ordering position.
    pub position: u64,
}
/// An individual target and its calculated totals.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct Target {
    /// Server-assigned target ID.
    #[schemars(with = "String")]
    pub id: TargetId,
    /// Target metric, when configured.
    pub target_metric: Option<TargetMetric>,
    /// Target value, when configured.
    pub target_value: Option<f64>,
    /// Display name.
    pub name: String,
    /// Parent target-set ID.
    #[schemars(with = "String")]
    pub target_set_id: TargetSetId,
    /// Calculated base-year emissions.
    pub base_year_total_emissions: Option<f64>,
    /// Calculated reduction percentage.
    pub reduction_percentage: Option<f64>,
    /// Calculated target-year emissions.
    pub target_year_total_emissions: Option<f64>,
    /// Non-negative ordering position.
    pub position: u64,
}
/// Fields accepted when updating an individual target.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TargetInput {
    /// Target metric.
    pub target_metric: Option<TargetMetric>,
    /// Target value.
    pub target_value: Option<f64>,
}
/// Allowed target-year bounds, if available.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct TargetYearRange {
    /// Inclusive lower year bound.
    pub min_year: Option<u64>,
    /// Inclusive upper year bound.
    pub max_year: Option<u64>,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct UpdateWire<'a, T> {
    id: T,
    #[serde(flatten)]
    input: &'a TargetInput,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SetUpdateWire<'a> {
    id: TargetSetId,
    #[serde(flatten)]
    input: &'a TargetSetInput,
}
mod requests {
    use super::{
        Method, RequestSpec, SETS_V1, SETS_V2, SetUpdateWire, TARGET_V1, Target, TargetId,
        TargetInput, TargetSet, TargetSetId, TargetSetInput, TargetYearRange, UpdateWire,
    };
    pub(super) fn sets() -> RequestSpec<(), Vec<TargetSet>> {
        RequestSpec::new(Method::GET, SETS_V2, None, None)
    }
    pub(super) fn create_set() -> RequestSpec<(), TargetSet> {
        RequestSpec::new(Method::POST, SETS_V1, None, None)
    }
    pub(super) fn update_set(
        id: TargetSetId,
        input: &TargetSetInput,
    ) -> RequestSpec<SetUpdateWire<'_>, TargetSet> {
        RequestSpec::new(
            Method::PUT,
            format!("{SETS_V1}/{id}"),
            None,
            Some(SetUpdateWire { id, input }),
        )
    }
    pub(super) fn list(id: TargetSetId) -> RequestSpec<(), Vec<Target>> {
        RequestSpec::new(Method::GET, format!("{SETS_V1}/{id}/targets"), None, None)
    }
    pub(super) fn year_range(id: TargetSetId) -> RequestSpec<(), TargetYearRange> {
        RequestSpec::new(
            Method::GET,
            format!("{SETS_V1}/{id}/target-year-range"),
            None,
            None,
        )
    }
    pub(super) fn update(
        id: TargetId,
        input: &TargetInput,
    ) -> RequestSpec<UpdateWire<'_, TargetId>, Target> {
        RequestSpec::new(
            Method::PUT,
            format!("{TARGET_V1}/{id}"),
            None,
            Some(UpdateWire { id, input }),
        )
    }
}
/// Target operations for a selected company.
#[derive(Clone, Copy)]
pub struct Targets<'a> {
    core: &'a ClientCore,
}
impl Targets<'_> {
    /// Reads the company's target set.
    ///
    /// # Errors
    /// Returns an error when the service returns zero or multiple sets, or a request fails.
    pub async fn read_set(&self) -> Result<TargetSet> {
        let sets = self.core.execute(requests::sets()).await?;
        match sets.as_slice() {
            [set] => Ok(set.clone()),
            _ => Err(Error::protocol(format!(
                "expected exactly one target set for the selected company, received {}",
                sets.len()
            ))),
        }
    }
    /// Creates the default company target set.
    ///
    /// # Errors
    /// Returns an error if a set already exists or the request fails.
    pub async fn create_set(&self) -> Result<TargetSet> {
        self.core.execute(requests::create_set()).await
    }
    /// Updates the existing company target set.
    ///
    /// # Errors
    /// Returns an error if the set is missing or ambiguous, or a request fails.
    pub async fn update_set(&self, input: &TargetSetInput) -> Result<TargetSet> {
        let set = self.read_set().await?;
        self.core.execute(requests::update_set(set.id, input)).await
    }
    /// Lists targets in the company's set.
    ///
    /// # Errors
    /// Returns an error if the set is missing or ambiguous, or a request fails.
    pub async fn list(&self) -> Result<Vec<Target>> {
        let set = self.read_set().await?;
        self.core.execute(requests::list(set.id)).await
    }
    /// Reads the allowed year range for the company's set.
    ///
    /// # Errors
    /// Returns an error if the set is missing or ambiguous, or a request fails.
    pub async fn year_range(&self) -> Result<TargetYearRange> {
        let set = self.read_set().await?;
        self.core.execute(requests::year_range(set.id)).await
    }
    /// Updates one target using its ID and ID-free input.
    ///
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn update(&self, id: TargetId, input: &TargetInput) -> Result<Target> {
        self.core.execute(requests::update(id, input)).await
    }
}
impl Client<CompanyScoped> {
    /// Accesses the selected company's targets.
    #[must_use]
    pub fn targets(&self) -> Targets<'_> {
        Targets { core: self.core() }
    }
}
#[cfg(test)]
mod tests;
