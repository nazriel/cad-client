//! Simulation groups, actions and manipulations.
use crate::{
    Client, CompanyScoped, Error, Result,
    client::ClientCore,
    domains::DeleteResult,
    ids::{
        ActivityCategoryId, OrganizationalUnitId, SimulationActionId, SimulationGroupId,
        SimulationId, SimulationManipulationId,
    },
    protocol::RequestSpec,
};
use reqwest::Method;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Lifecycle status of a simulation resource.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum EntityStatus {
    Draft,
    Active,
    Deleted,
}
/// Manipulation calculation type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ManipulationType {
    PercentageChangePerYear,
    PercentageChangeByEndYear,
    AbsoluteValueByEndYear,
    AbsoluteChangePerYear,
    AbsoluteChangeByEndYear,
}
macro_rules! resource {
    ($input:ident, $output:ident, $id:ty, {$($(#[$attr:meta])* $field:ident: $ty:ty),* $(,)?}) => {
        #[doc=concat!("Input for ", stringify!($output), ".")]
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
        #[serde(rename_all="camelCase", deny_unknown_fields)]
        pub struct $input { $( $(#[$attr])* pub $field: $ty, )* }
        #[doc=concat!("A simulation ", stringify!($output), ".")]
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
        #[serde(rename_all="camelCase")]
        pub struct $output { /// Resource ID.
            #[schemars(with="String")] pub id:$id, $( $(#[$attr])* pub $field:$ty, )* }
    };
}
resource!(GroupInput, SimulationGroup, SimulationGroupId, {
    /// Parent simulation ID.
    #[schemars(with="String")] simulation_id: SimulationId,
    /// Description.
    description: String,
    /// Position among groups.
    position: u64
});
resource!(ActionInput, SimulationAction, SimulationActionId, {
    /// Parent group ID.
    #[schemars(with="String")] group_id: SimulationGroupId,
    /// Description.
    description: String,
    /// Whether active.
    is_active: bool,
    /// First year.
    start_year: u64,
    /// Last year, at most 2050.
    #[schemars(range(max=2050))] end_year: u64,
    /// Organizational unit ID.
    #[schemars(with="String")] organization_unit_id: OrganizationalUnitId,
    /// Activity category, if selected.
    #[schemars(with="Option<String>")] activity_category_id: Option<ActivityCategoryId>,
    /// Sibling order.
    position: i64
});
resource!(ManipulationInput, SimulationManipulation, SimulationManipulationId, {
    /// Description.
    description: String,
    /// Parent action ID.
    #[schemars(with="String")] action_id: SimulationActionId,
    /// First year.
    start_year: u64,
    /// Last year, at most 2050.
    #[schemars(range(max=2050))] end_year: u64,
    /// Change value.
    value: f64,
    /// Type of calculation.
    manipulation_type: ManipulationType,
    /// Organizational unit ID.
    #[schemars(with="String")] organization_unit_id: OrganizationalUnitId,
    /// Activity category, if selected.
    #[schemars(with="Option<String>")] activity_category_id: Option<ActivityCategoryId>,
    /// Sibling order.
    position: i64
});
trait ValidateInput {
    fn validate(&self) -> Result<()>;
}
impl ValidateInput for GroupInput {
    fn validate(&self) -> Result<()> {
        Ok(())
    }
}
impl ValidateInput for ActionInput {
    fn validate(&self) -> Result<()> {
        if self.end_year > 2050 {
            Err(Error::InvalidInput {
                message: "endYear must be at most 2050".into(),
            })
        } else {
            Ok(())
        }
    }
}
impl ValidateInput for ManipulationInput {
    fn validate(&self) -> Result<()> {
        if self.end_year > 2050 || !self.value.is_finite() {
            Err(Error::InvalidInput {
                message: "endYear must be at most 2050 and value must be finite".into(),
            })
        } else {
            Ok(())
        }
    }
}
/// Result of changing a group's status.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct GroupStatusResult {
    /// Updated group.
    pub group: SimulationGroup,
    /// Affected actions.
    pub actions: Vec<SimulationAction>,
    /// Affected manipulations.
    pub manipulations: Vec<SimulationManipulation>,
}
/// Result of changing an action's status.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct ActionStatusResult {
    /// Updated action.
    pub action: SimulationAction,
    /// Affected manipulations.
    pub manipulations: Vec<SimulationManipulation>,
}
/// A predefined action template.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct ActionTemplate {
    /// Template ID.
    pub id: String,
    /// Description.
    pub description: String,
    /// Organizational unit.
    #[schemars(with = "String")]
    pub organization_unit_id: OrganizationalUnitId,
    /// Activity category.
    #[schemars(with = "Option<String>")]
    pub activity_category_id: Option<ActivityCategoryId>,
    /// Start year.
    pub start_year: i64,
    /// End year.
    pub end_year: i64,
}
/// A predefined manipulation template.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct ManipulationTemplate {
    /// Template action identifier.
    pub action_id: String,
    /// Organizational unit.
    #[schemars(with = "String")]
    pub organization_unit_id: OrganizationalUnitId,
    /// Activity category.
    #[schemars(with = "Option<String>")]
    pub activity_category_id: Option<ActivityCategoryId>,
    /// Manipulation type label.
    pub manipulation_type: String,
    /// Value.
    pub value: f64,
}
/// Available action and manipulation templates.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct ActionTemplates {
    /// Action templates.
    pub actions: Vec<ActionTemplate>,
    /// Manipulation templates.
    pub manipulations: Vec<ManipulationTemplate>,
}
#[derive(Serialize)]
struct UpdateWire<'a, I, T> {
    id: I,
    #[serde(flatten)]
    input: &'a T,
}
#[derive(Serialize)]
struct StatusWire {
    status: EntityStatus,
}
macro_rules! client_resource {
    ($handle:ident,$accessor:ident,$id:ty,$input:ty,$output:ty,$status_output:ty,$path:literal) => {
        #[doc=concat!("Company-scoped ", stringify!($handle), " operations.")]
        #[derive(Clone, Copy)]
        pub struct $handle<'a> {
            core: &'a ClientCore,
        }
        impl $handle<'_> {
            /// Get a resource by ID.
            /// # Errors
            /// Returns an error when the request fails.
            pub async fn get(&self, id: $id) -> Result<$output> {
                self.core
                    .execute(RequestSpec::<(), $output>::new(
                        Method::GET,
                        format!("{}/{id}", $path),
                        None,
                        None,
                    ))
                    .await
            }
            /// Create a resource.
            /// # Errors
            /// Returns an error when the request fails.
            pub async fn create(&self, input: &$input) -> Result<$output> {
                input.validate()?;
                self.core
                    .execute(RequestSpec::new(Method::POST, $path, None, Some(input)))
                    .await
            }
            /// Update a resource using the ID in the path and body.
            /// # Errors
            /// Returns an error when the request fails.
            pub async fn update(&self, id: $id, input: &$input) -> Result<$output> {
                input.validate()?;
                self.core
                    .execute(RequestSpec::new(
                        Method::PUT,
                        format!("{}/{id}", $path),
                        None,
                        Some(UpdateWire { id, input }),
                    ))
                    .await
            }
            /// Delete a resource.
            /// # Errors
            /// Returns an error when the request fails.
            pub async fn delete(&self, id: $id) -> Result<DeleteResult<$id>> {
                self.core
                    .execute(RequestSpec::<(), DeleteResult<$id>>::new(
                        Method::DELETE,
                        format!("{}/{id}", $path),
                        None,
                        None,
                    ))
                    .await
            }
            /// Change a resource's status.
            /// # Errors
            /// Returns an error when the request fails.
            pub async fn set_status(
                &self,
                id: $id,
                status: EntityStatus,
            ) -> Result<$status_output> {
                self.core
                    .execute(RequestSpec::new(
                        Method::PATCH,
                        format!("{}/{id}/status", $path),
                        None,
                        Some(StatusWire { status }),
                    ))
                    .await
            }
        }
        impl Client<CompanyScoped> {
            #[doc=concat!("Access ",stringify!($handle)," operations.")]
            #[must_use]
            pub fn $accessor(&self) -> $handle<'_> {
                $handle { core: self.core() }
            }
        }
    };
}
client_resource!(
    SimulationGroups,
    simulation_groups,
    SimulationGroupId,
    GroupInput,
    SimulationGroup,
    GroupStatusResult,
    "/api/simulations/v1/groups"
);
client_resource!(
    SimulationActions,
    simulation_actions,
    SimulationActionId,
    ActionInput,
    SimulationAction,
    ActionStatusResult,
    "/api/simulations/v1/actions"
);
client_resource!(
    SimulationManipulations,
    simulation_manipulations,
    SimulationManipulationId,
    ManipulationInput,
    SimulationManipulation,
    SimulationManipulation,
    "/api/simulations/v1/manipulations"
);
fn filters(values: &[(&str, Option<String>)]) -> Option<Vec<(String, String)>> {
    let values: Vec<_> = values
        .iter()
        .filter_map(|(key, value)| {
            value
                .as_ref()
                .map(|value| ((*key).to_owned(), value.clone()))
        })
        .collect();
    if values.is_empty() {
        None
    } else {
        Some(values)
    }
}
impl SimulationGroups<'_> {
    /// List groups, optionally filtered by simulation.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn list(&self, simulation: Option<SimulationId>) -> Result<Vec<SimulationGroup>> {
        self.core
            .execute(RequestSpec::<(), Vec<SimulationGroup>>::new(
                Method::GET,
                "/api/simulations/v1/groups",
                filters(&[("simulationId_equals", simulation.map(|id| id.to_string()))]),
                None,
            ))
            .await
    }
}
impl SimulationActions<'_> {
    /// List actions using API filters.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn list(
        &self,
        simulation: Option<SimulationId>,
        group: Option<SimulationGroupId>,
    ) -> Result<Vec<SimulationAction>> {
        self.core
            .execute(RequestSpec::<(), Vec<SimulationAction>>::new(
                Method::GET,
                "/api/simulations/v1/actions",
                filters(&[
                    ("simulationId_equals", simulation.map(|id| id.to_string())),
                    ("groupId_equals", group.map(|id| id.to_string())),
                ]),
                None,
            ))
            .await
    }
    /// List action and manipulation templates.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn templates(&self) -> Result<ActionTemplates> {
        self.core
            .execute(RequestSpec::<(), ActionTemplates>::new(
                Method::GET,
                "/api/simulations/v1/actions/templates",
                None,
                None,
            ))
            .await
    }
}
impl SimulationManipulations<'_> {
    /// List manipulations using API filters.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn list(
        &self,
        simulation: Option<SimulationId>,
        group: Option<SimulationGroupId>,
        action: Option<SimulationActionId>,
    ) -> Result<Vec<SimulationManipulation>> {
        self.core
            .execute(RequestSpec::<(), Vec<SimulationManipulation>>::new(
                Method::GET,
                "/api/simulations/v1/manipulations",
                filters(&[
                    ("simulationId_equals", simulation.map(|id| id.to_string())),
                    ("groupId_equals", group.map(|id| id.to_string())),
                    ("actionId_equals", action.map(|id| id.to_string())),
                ]),
                None,
            ))
            .await
    }
}
