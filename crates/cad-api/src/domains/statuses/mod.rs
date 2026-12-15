//! Company status, status-group and status-set operations.

use crate::{
    Client, CompanyScoped, Result,
    client::ClientCore,
    ids::{ReportingPeriodId, StatusGroupId, StatusId, StatusSetId},
    protocol::RequestSpec,
};
use reqwest::Method;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

const STATUSES_PATH: &str = "/api/statuses/v1/statuses";
const GROUPS_PATH: &str = "/api/statuses/v1/status-groups";
const SETS_PATH: &str = "/api/statuses/v1/status-sets";

/// A status returned by the platform.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    /// Status identifier.
    #[schemars(with = "String")]
    pub id: StatusId,
    /// Status name.
    pub name: String,
    /// Status description.
    pub description: String,
    /// Group containing this status.
    #[schemars(with = "String")]
    pub status_group_id: StatusGroupId,
    /// Associated query identifier.
    #[schemars(with = "String")]
    pub query_id: Uuid,
    /// Whether this status is achieved.
    pub is_achieved: bool,
    /// Non-negative ordering position.
    pub position: u64,
}
/// A group of statuses.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct StatusGroup {
    /// Group identifier.
    #[schemars(with = "String")]
    pub id: StatusGroupId,
    /// Group name.
    pub name: String,
    /// Associated status set, if any.
    #[schemars(with = "Option<String>")]
    pub status_set_id: Option<StatusSetId>,
    /// Warning count.
    pub warnings: u64,
    /// Non-negative ordering position.
    pub position: u64,
}
/// A set of status groups.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct StatusSet {
    /// Set identifier.
    #[schemars(with = "String")]
    pub id: StatusSetId,
    /// Set name.
    pub name: String,
    /// Associated reporting period, if any.
    #[schemars(with = "Option<String>")]
    pub reporting_period_id: Option<ReportingPeriodId>,
    /// Warning count.
    pub warnings: u64,
    /// Non-negative ordering position.
    pub position: u64,
}
mod requests {
    use super::{
        GROUPS_PATH, Method, RequestSpec, SETS_PATH, STATUSES_PATH, Status, StatusGroup, StatusSet,
    };
    pub(super) fn list() -> RequestSpec<(), Vec<Status>> {
        RequestSpec::new(Method::GET, STATUSES_PATH, None, None)
    }
    pub(super) fn groups() -> RequestSpec<(), Vec<StatusGroup>> {
        RequestSpec::new(Method::GET, GROUPS_PATH, None, None)
    }
    pub(super) fn sets() -> RequestSpec<(), Vec<StatusSet>> {
        RequestSpec::new(Method::GET, SETS_PATH, None, None)
    }
}
/// Status operations for a selected company.
#[derive(Clone, Copy)]
pub struct Statuses<'client> {
    core: &'client ClientCore,
}
impl Statuses<'_> {
    /// Lists statuses.
    ///
    /// # Errors
    /// Returns an error for transport, protocol, authentication or API failures.
    pub async fn list(&self) -> Result<Vec<Status>> {
        self.core.execute(requests::list()).await
    }
    /// Lists status groups.
    ///
    /// # Errors
    /// Returns an error for transport, protocol, authentication or API failures.
    pub async fn list_groups(&self) -> Result<Vec<StatusGroup>> {
        self.core.execute(requests::groups()).await
    }
    /// Lists status sets.
    ///
    /// # Errors
    /// Returns an error for transport, protocol, authentication or API failures.
    pub async fn list_sets(&self) -> Result<Vec<StatusSet>> {
        self.core.execute(requests::sets()).await
    }
}
impl Client<CompanyScoped> {
    /// Accesses the selected company's status operations.
    #[must_use]
    pub fn statuses(&self) -> Statuses<'_> {
        Statuses { core: self.core() }
    }
}
#[cfg(test)]
mod tests;
