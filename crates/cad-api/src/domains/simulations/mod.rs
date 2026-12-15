//! Simulation operations and results.
mod resources;
use crate::{
    Client, CompanyScoped, Error, Result,
    client::ClientCore,
    domains::DeleteResult,
    ids::{
        ActivityCategoryId, ActivityGroupId, OrganizationalUnitId, ReportingPeriodId,
        SimulationActionId, SimulationId, SimulationResultId,
    },
    protocol::RequestSpec,
};
use reqwest::Method;
pub use resources::{
    ActionInput, ActionStatusResult, ActionTemplate, ActionTemplates, EntityStatus, GroupInput,
    GroupStatusResult, ManipulationInput, ManipulationTemplate, ManipulationType, SimulationAction,
    SimulationActions, SimulationGroup, SimulationGroups, SimulationManipulation,
    SimulationManipulations,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
const PATH: &str = "/api/simulations/v1/simulations";
/// Simulation settings accepted when updating a simulation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SimulationInput {
    /// Simulation description.
    pub description: String,
    /// Source reporting period.
    #[schemars(with = "String")]
    pub reporting_period_id: ReportingPeriodId,
    /// First simulation year.
    pub start_year: u64,
    /// Last simulation year.
    pub end_year: u64,
    /// Non-negative ordering position.
    pub position: u64,
}
/// A simulation returned by the platform.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct Simulation {
    /// Simulation ID.
    #[schemars(with = "String")]
    pub id: SimulationId,
    /// Simulation description.
    pub description: String,
    /// Source reporting period.
    #[schemars(with = "String")]
    pub reporting_period_id: ReportingPeriodId,
    /// First simulation year.
    pub start_year: u64,
    /// Last simulation year.
    pub end_year: u64,
    /// Non-negative ordering position.
    pub position: u64,
}
/// State of a calculation task.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum TaskStatus {
    Pending,
    Started,
    Success,
    Failure,
    Retry,
    Revoked,
}
/// Current calculation state.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct SimulationStatus {
    /// Platform message.
    pub msg: String,
    /// Task identifier, when present.
    pub task_id: Option<String>,
    /// Current task status.
    pub task_status: TaskStatus,
}
/// One simulation result.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct SimulationResult {
    /// Result ID.
    #[schemars(with = "String")]
    pub id: SimulationResultId,
    /// Simulation ID.
    #[schemars(with = "String")]
    pub simulation_id: SimulationId,
    /// Action ID, if applicable.
    #[schemars(with = "Option<String>")]
    pub action_id: Option<SimulationActionId>,
    /// Activity category ID.
    #[schemars(with = "String")]
    pub activity_category_id: ActivityCategoryId,
    /// Activity group ID.
    #[schemars(with = "String")]
    pub activity_group_id: ActivityGroupId,
    /// Organizational unit, if applicable.
    #[schemars(with = "Option<String>")]
    pub organization_unit_id: Option<OrganizationalUnitId>,
    /// Result year, when available.
    pub year: Option<i64>,
    /// Emissions in CO2 equivalent.
    #[serde(rename = "valueCo2eq")]
    pub value_co2eq: f64,
}
/// A page of simulation results.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct SimulationResults {
    /// Total number of results.
    pub total: u64,
    /// Results in this page.
    pub items: Vec<SimulationResult>,
    /// One-based page number.
    pub page: u64,
    /// Page size.
    pub limit: u64,
}
#[derive(Serialize)]
struct UpdateWire<'a> {
    id: SimulationId,
    #[serde(flatten)]
    input: &'a SimulationInput,
}
mod requests {
    use super::{
        DeleteResult, Method, PATH, RequestSpec, Simulation, SimulationId, SimulationInput,
        SimulationResults, SimulationStatus, UpdateWire, Value,
    };
    pub(super) fn list() -> RequestSpec<(), Vec<Simulation>> {
        RequestSpec::new(Method::GET, PATH, None, None)
    }
    pub(super) fn get(id: SimulationId) -> RequestSpec<(), Simulation> {
        RequestSpec::new(Method::GET, format!("{PATH}/{id}"), None, None)
    }
    pub(super) fn update(
        id: SimulationId,
        input: &SimulationInput,
    ) -> RequestSpec<UpdateWire<'_>, Simulation> {
        RequestSpec::new(
            Method::PUT,
            format!("{PATH}/{id}"),
            None,
            Some(UpdateWire { id, input }),
        )
    }
    pub(super) fn delete(id: SimulationId) -> RequestSpec<(), DeleteResult<SimulationId>> {
        RequestSpec::new(Method::DELETE, format!("{PATH}/{id}"), None, None)
    }
    pub(super) fn status(id: SimulationId) -> RequestSpec<(), SimulationStatus> {
        RequestSpec::new(Method::GET, format!("{PATH}/{id}/status"), None, None)
    }
    pub(super) fn results(
        id: SimulationId,
        page: u64,
        limit: u64,
    ) -> RequestSpec<(), SimulationResults> {
        RequestSpec::new(
            Method::GET,
            format!("{PATH}/{id}/results"),
            Some(vec![
                ("page".into(), page.to_string()),
                ("limit".into(), limit.to_string()),
            ]),
            None,
        )
    }
    pub(super) fn calculate(id: SimulationId) -> RequestSpec<(), Option<Value>> {
        RequestSpec::new(Method::PUT, format!("{PATH}/{id}/calculate"), None, None)
    }
}
/// Company-scoped simulation operations.
#[derive(Clone, Copy)]
pub struct Simulations<'a> {
    core: &'a ClientCore,
}
impl Simulations<'_> {
    /// List simulations.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn list(&self) -> Result<Vec<Simulation>> {
        self.core.execute(requests::list()).await
    }
    /// Get a simulation.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn get(&self, id: SimulationId) -> Result<Simulation> {
        self.core.execute(requests::get(id)).await
    }
    /// Update a simulation.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn update(&self, id: SimulationId, input: &SimulationInput) -> Result<Simulation> {
        self.core.execute(requests::update(id, input)).await
    }
    /// Delete a simulation.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn delete(&self, id: SimulationId) -> Result<DeleteResult<SimulationId>> {
        self.core.execute(requests::delete(id)).await
    }
    /// Get a simulation's calculation status.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn status(&self, id: SimulationId) -> Result<SimulationStatus> {
        self.core.execute(requests::status(id)).await
    }
    /// Get one page of simulation results.
    /// # Errors
    /// Returns an error for an invalid page or limit, or a failed request.
    pub async fn results(
        &self,
        id: SimulationId,
        page: u64,
        limit: u64,
    ) -> Result<SimulationResults> {
        if page == 0 || !(1..=1000).contains(&limit) {
            return Err(Error::InvalidInput {
                message: "page must be positive and limit must be between 1 and 1000".into(),
            });
        }
        self.core.execute(requests::results(id, page, limit)).await
    }
    /// Start a calculation. The published API does not specify the JSON response shape.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn calculate(&self, id: SimulationId) -> Result<Option<Value>> {
        self.core.execute(requests::calculate(id)).await
    }
}
impl Client<CompanyScoped> {
    /// Access simulations.
    #[must_use]
    pub fn simulations(&self) -> Simulations<'_> {
        Simulations { core: self.core() }
    }
}
#[cfg(test)]
mod tests;
