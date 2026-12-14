//! Geographic location lookup.
use crate::{Client, CompanyScoped, Result, client::ClientCore, protocol::RequestSpec};
use reqwest::Method;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Coordinates and label of a resolved location.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct LocationData {
    /// Latitude in degrees.
    pub latitude: f64,
    /// Longitude in degrees.
    pub longitude: f64,
    /// Country code, when available.
    pub country_code: Option<String>,
    /// Human-readable label.
    pub label: String,
}
fn lookup_request(search_term: &str) -> RequestSpec<(), LocationData> {
    RequestSpec::new(
        Method::GET,
        "/api/locations/v1/location-details",
        Some(vec![("searchTerm".into(), search_term.into())]),
        None,
    )
}
/// Location lookup operations.
#[derive(Clone, Copy)]
pub struct Locations<'a> {
    core: &'a ClientCore,
}
impl Locations<'_> {
    /// Resolve a search term to location details.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn lookup(&self, search_term: &str) -> Result<LocationData> {
        self.core.execute(lookup_request(search_term)).await
    }
}
impl Client<CompanyScoped> {
    /// Access location lookup.
    #[must_use]
    pub fn locations(&self) -> Locations<'_> {
        Locations { core: self.core() }
    }
}
#[cfg(test)]
mod tests;
