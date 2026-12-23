//! Carbon+Alt+Delete API capabilities.
//!
//! Each handle is available only from the client state required by its service:
//! session-level capabilities use [`Client<Connected>`](crate::Client), while
//! company resources use [`Client<CompanyScoped>`](crate::Client). This keeps
//! authentication and company selection in the type system while individual
//! handles keep HTTP details local to their domain.

pub mod activities;
pub mod benchmarks;
pub mod business_metrics;
pub mod companies;
pub mod company_templates;
pub mod documents;
pub mod imports;
pub mod inventory_lines;
pub mod locations;
pub mod organizational_units;
pub mod reporting_periods;
pub mod reports;
pub mod requests;
pub mod simulations;
pub mod statuses;
pub mod tags;
pub mod targets;
pub mod uncertainties;
pub mod units;
pub mod user_roles;
pub mod users;

// Keep existing SDK import paths working as API domains own these resources.
pub use activities::{activity_categories, activity_groups};
pub use tags::{custom_fields, custom_options};

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The common response returned by CAD delete endpoints.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct DeleteResult<Id> {
    /// Identifier of the deleted resource.
    #[schemars(with = "String")]
    pub id: Id,
    /// Localized message returned by the service.
    pub msg: String,
}

pub mod product_footprints;

pub mod risks;
pub mod settings;

pub mod comments;

pub mod emission_factors;

pub mod bulk_matching;
