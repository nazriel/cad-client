//! Company units and unit classes.
use crate::{
    Client, CompanyScoped, Error, Result,
    client::ClientCore,
    domains::DeleteResult,
    ids::{CompanyId, UnitClassId, UnitId},
    protocol::RequestSpec,
};
use reqwest::Method;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

mod cad_types {
    use schemars::JsonSchema;
    use serde::{Deserialize, Serialize};
    /// A stable unit-class slug.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
    #[serde(rename_all = "SCREAMING_SNAKE_CASE")]
    pub enum UnitClassSlug {
        Weight,
        Volume,
        Surface,
        WeightDistance,
        PassengerDistance,
        VehicleDistance,
        VolumeDistance,
        NumberDistance,
        Distance,
        Energy,
        Number,
        CurrencyEur,
        CurrencyUsd,
        CurrencyGbp,
        CurrencyDkk,
        Time,
        NumberOverTime,
        Workload,
        HotelStays,
        WeightTime,
        SurfaceTime,
        DistanceTime,
        Passenger,
        Pollution,
        Custom,
    }
}
pub use cad_types::UnitClassSlug;

/// A measurement unit returned by the platform.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct Unit {
    /// Unit name.
    pub name: String,
    /// Non-negative ordering value.
    pub sequence: f64,
    /// Whether this unit is visible.
    pub visible: bool,
    /// Unit ID.
    #[schemars(with = "String")]
    pub id: UnitId,
    /// Unit class ID.
    #[schemars(with = "String")]
    pub unit_class_id: UnitClassId,
    /// Owning company, if company-specific.
    #[schemars(with = "Option<String>")]
    pub company_id: Option<CompanyId>,
    /// Compound reference, when available.
    pub compound_reference: Option<String>,
}
/// Input to create or update a unit; the platform assigns the ID and class.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct UnitInput {
    /// Unit name.
    pub name: String,
    /// Non-negative ordering value.
    #[schemars(range(min = 0.0))]
    pub sequence: f64,
    /// Whether this unit is visible.
    pub visible: bool,
}
impl UnitInput {
    fn validate(&self) -> Result<()> {
        if self.sequence.is_finite() && self.sequence >= 0.0 {
            Ok(())
        } else {
            Err(Error::InvalidInput {
                message: "unit sequence must be finite and non-negative".into(),
            })
        }
    }
}
/// A unit classification.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct UnitClass {
    /// Class name.
    pub name: String,
    /// Non-negative ordering value.
    pub sequence: f64,
    /// Class ID.
    #[schemars(with = "String")]
    pub id: UnitClassId,
    /// Stable class slug.
    pub slug: UnitClassSlug,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct UpdateWire<'a> {
    id: UnitId,
    #[serde(flatten)]
    input: &'a UnitInput,
}
mod requests {
    use super::{
        DeleteResult, Method, RequestSpec, Unit, UnitClass, UnitId, UnitInput, UpdateWire,
    };
    const PATH: &str = "/api/units/v1/units";
    pub(super) fn list(name: Option<&str>) -> RequestSpec<(), Vec<Unit>> {
        RequestSpec::new(
            Method::GET,
            PATH,
            name.map(|n| vec![("name_equals".into(), n.into())]),
            None,
        )
    }
    pub(super) fn get(id: UnitId) -> RequestSpec<(), Unit> {
        RequestSpec::new(Method::GET, format!("{PATH}/{id}"), None, None)
    }
    pub(super) fn create(input: &UnitInput) -> RequestSpec<&UnitInput, Unit> {
        RequestSpec::new(Method::POST, PATH, None, Some(input))
    }
    pub(super) fn update(id: UnitId, input: &UnitInput) -> RequestSpec<UpdateWire<'_>, Unit> {
        RequestSpec::new(
            Method::PUT,
            format!("{PATH}/{id}"),
            None,
            Some(UpdateWire { id, input }),
        )
    }
    pub(super) fn delete(id: UnitId) -> RequestSpec<(), DeleteResult<UnitId>> {
        RequestSpec::new(Method::DELETE, format!("{PATH}/{id}"), None, None)
    }
    pub(super) fn classes() -> RequestSpec<(), Vec<UnitClass>> {
        RequestSpec::new(Method::GET, "/api/units/v1/unit-classes", None, None)
    }
}
/// Company-scoped unit operations.
#[derive(Clone, Copy)]
pub struct Units<'a> {
    core: &'a ClientCore,
}
impl Units<'_> {
    /// List units, optionally filtering by exact name.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn list(&self, name: Option<&str>) -> Result<Vec<Unit>> {
        self.core.execute(requests::list(name)).await
    }
    /// Get a unit by ID.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn get(&self, id: UnitId) -> Result<Unit> {
        self.core.execute(requests::get(id)).await
    }
    /// Create a unit.
    /// # Errors
    /// Returns an error for invalid input or a failed request.
    pub async fn create(&self, input: &UnitInput) -> Result<Unit> {
        input.validate()?;
        self.core.execute(requests::create(input)).await
    }
    /// Replace a unit, using the same ID in the path and body.
    /// # Errors
    /// Returns an error for invalid input or a failed request.
    pub async fn update(&self, id: UnitId, input: &UnitInput) -> Result<Unit> {
        input.validate()?;
        self.core.execute(requests::update(id, input)).await
    }
    /// Delete a unit.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn delete(&self, id: UnitId) -> Result<DeleteResult<UnitId>> {
        self.core.execute(requests::delete(id)).await
    }
    /// List unit classes.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn list_classes(&self) -> Result<Vec<UnitClass>> {
        self.core.execute(requests::classes()).await
    }
}
impl Client<CompanyScoped> {
    /// Access unit and unit-class operations.
    #[must_use]
    pub fn units(&self) -> Units<'_> {
        Units { core: self.core() }
    }
}
#[cfg(test)]
mod tests;
