//! Risk units and climate risk results.
use crate::{
    Client, CompanyScoped, Error, Result,
    client::ClientCore,
    ids::{OrganizationalUnitId, ReportingPeriodId, RiskResultId, RiskUnitId, UnitId},
    protocol::RequestSpec,
};
use reqwest::Method;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Fields for creating or updating a risk unit.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RiskUnitInput {
    /// Name of the risk unit.
    pub label: String,
    /// Description.
    pub description: String,
    /// Associated organizational unit.
    #[schemars(with = "String")]
    pub organizational_unit_id: OrganizationalUnitId,
    /// Source location.
    pub location_source: String,
    /// Currency unit for revenue.
    #[schemars(with = "String")]
    pub revenue_currency_id: UnitId,
    /// Non-negative revenue, when known.
    #[schemars(range(min = 0.0))]
    pub revenue_value: Option<f64>,
}
impl RiskUnitInput {
    fn validate(&self) -> Result<()> {
        if self
            .revenue_value
            .is_some_and(|v| !v.is_finite() || v < 0.0)
        {
            return Err(Error::InvalidInput {
                message: "revenueValue must be finite and non-negative".into(),
            });
        }
        Ok(())
    }
}
/// A risk unit returned by the platform.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct RiskUnit {
    /// Risk unit ID.
    #[schemars(with = "String")]
    pub id: RiskUnitId,
    /// Risk unit fields.
    #[serde(flatten)]
    pub input: RiskUnitInput,
}
/// Paged risk units.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct RiskUnitsPage {
    /// Total count.
    pub total: u64,
    /// Returned units.
    pub items: Vec<RiskUnit>,
    /// One-based page.
    pub page: u64,
    /// Page size.
    pub limit: u64,
}
/// Risk unit attachment and comment counts.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct RiskUnitStat {
    /// Risk unit ID.
    #[schemars(with = "String")]
    pub id: RiskUnitId,
    /// Number of comments.
    pub count_comments: u64,
    /// Number of attachments.
    pub count_attachments: u64,
}
/// Paged risk-unit statistics.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct RiskUnitStatsPage {
    /// Total count.
    pub total: u64,
    /// Returned statistics.
    pub items: Vec<RiskUnitStat>,
    /// One-based page.
    pub page: u64,
    /// Page size.
    pub limit: u64,
}
/// Hazard represented by a result.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum HazardType {
    /// Carbon risk.
    Carbon,
    /// Energy risk.
    Energy,
    /// GDP risk.
    Gdp,
    /// Inland flood.
    InlandFlood,
    /// Coastal flood.
    CoastalFlood,
    /// Heat wave.
    HeatWave,
    /// Cold stress.
    ColdStress,
    /// Drought.
    Drought,
    /// Extreme rainfall.
    ExtremeRainfall,
    /// Severe storm.
    SevereStorm,
    /// Wildfire.
    Wildfire,
    /// Landslide.
    Landslide,
    /// Temperature change.
    TemperatureChange,
    /// Precipitation change.
    PrecipitationChange,
}
/// Climate scenario.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ClimateScenario {
    /// Low.
    Low,
    /// Intermediate.
    Intermediate,
    /// High.
    High,
}
/// Time horizon.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum TimeHorizon {
    /// Short term.
    ShortTerm,
    /// Mid term.
    MidTerm,
    /// Long term.
    LongTerm,
}
/// Calculated risk result.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct RiskUnitResult {
    /// Result ID.
    #[schemars(with = "String")]
    pub id: RiskResultId,
    /// Hazard.
    pub hazard_type: HazardType,
    /// Climate scenario.
    pub climate_scenario: ClimateScenario,
    /// Time horizon.
    pub time_horizon: TimeHorizon,
    /// Reporting period.
    #[schemars(with = "String")]
    pub reporting_period_id: ReportingPeriodId,
    /// Risk unit.
    #[schemars(with = "String")]
    pub risk_unit_id: RiskUnitId,
    /// Risk value, if available.
    pub risk_value: Option<f64>,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct UpdateWire<'a> {
    id: RiskUnitId,
    #[serde(flatten)]
    input: &'a RiskUnitInput,
}
mod requests {
    use super::{
        Method, ReportingPeriodId, RequestSpec, RiskUnit, RiskUnitId, RiskUnitInput,
        RiskUnitResult, RiskUnitStatsPage, RiskUnitsPage, UpdateWire,
    };
    const UNITS: &str = "/api/risks/v1/risk-units";
    pub(super) fn page<T>(
        path: String,
        page: u64,
        limit: u64,
        order: Option<&str>,
    ) -> RequestSpec<(), T> {
        let mut q = vec![
            ("page".into(), page.to_string()),
            ("limit".into(), limit.to_string()),
        ];
        if let Some(o) = order {
            q.push(("order".into(), o.into()));
        }
        RequestSpec::new(Method::GET, path, Some(q), None)
    }
    pub(super) fn units(
        page_number: u64,
        limit: u64,
        order: Option<&str>,
    ) -> RequestSpec<(), RiskUnitsPage> {
        page(UNITS.into(), page_number, limit, order)
    }
    pub(super) fn stats(
        page_number: u64,
        limit: u64,
        order: Option<&str>,
    ) -> RequestSpec<(), RiskUnitStatsPage> {
        page(format!("{UNITS}/stats"), page_number, limit, order)
    }
    pub(super) fn create(input: &RiskUnitInput) -> RequestSpec<&RiskUnitInput, RiskUnit> {
        RequestSpec::new(Method::POST, UNITS, None, Some(input))
    }
    pub(super) fn update(
        id: RiskUnitId,
        input: &RiskUnitInput,
    ) -> RequestSpec<UpdateWire<'_>, RiskUnit> {
        RequestSpec::new(
            Method::PUT,
            format!("{UNITS}/{id}"),
            None,
            Some(UpdateWire { id, input }),
        )
    }
    pub(super) fn duplicate(id: RiskUnitId) -> RequestSpec<(), RiskUnit> {
        RequestSpec::new(Method::POST, format!("{UNITS}/{id}/duplicate"), None, None)
    }
    pub(super) fn results(
        period: ReportingPeriodId,
        unit: RiskUnitId,
    ) -> RequestSpec<(), Vec<RiskUnitResult>> {
        RequestSpec::new(
            Method::GET,
            "/api/risks/v1/risk-results",
            Some(vec![
                ("reportingPeriodId_equals".into(), period.to_string()),
                ("riskUnitId_equals".into(), unit.to_string()),
            ]),
            None,
        )
    }
}
/// Company-scoped risk operations.
#[derive(Clone, Copy)]
pub struct Risks<'a> {
    core: &'a ClientCore,
}
impl Risks<'_> {
    /// List risk units.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn list(&self, page: u64, limit: u64, order: Option<&str>) -> Result<RiskUnitsPage> {
        self.core.execute(requests::units(page, limit, order)).await
    }
    /// List risk unit statistics.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn stats(
        &self,
        page: u64,
        limit: u64,
        order: Option<&str>,
    ) -> Result<RiskUnitStatsPage> {
        self.core.execute(requests::stats(page, limit, order)).await
    }
    /// Create a risk unit.
    /// # Errors
    /// Returns an error for invalid input or a failed request.
    pub async fn create(&self, input: &RiskUnitInput) -> Result<RiskUnit> {
        input.validate()?;
        self.core.execute(requests::create(input)).await
    }
    /// Replace a risk unit.
    /// # Errors
    /// Returns an error for invalid input or a failed request.
    pub async fn update(&self, id: RiskUnitId, input: &RiskUnitInput) -> Result<RiskUnit> {
        input.validate()?;
        self.core.execute(requests::update(id, input)).await
    }
    /// Duplicate a risk unit.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn duplicate(&self, id: RiskUnitId) -> Result<RiskUnit> {
        self.core.execute(requests::duplicate(id)).await
    }
    /// List results for a reporting period and risk unit.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn results(
        &self,
        period: ReportingPeriodId,
        unit: RiskUnitId,
    ) -> Result<Vec<RiskUnitResult>> {
        self.core.execute(requests::results(period, unit)).await
    }
}
impl Client<CompanyScoped> {
    /// Access risk operations.
    #[must_use]
    pub fn risks(&self) -> Risks<'_> {
        Risks { core: self.core() }
    }
}
#[cfg(test)]
mod tests;
