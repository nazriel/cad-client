//! Cursor-paginated inventory exports.
use crate::{
    Client, CompanyScoped, Error, Result,
    client::ClientCore,
    ids::{ActivityCategoryId, InventoryLineId, OrganizationalUnitId, ReportingPeriodId},
    protocol::RequestSpec,
};
use jiff::civil::Date;
use reqwest::Method;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
const PATH: &str = "/api/reports/v2/inventory-export";
const fn default_limit() -> u16 {
    100
}
/// Filters and cursor for an inventory-export page.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct InventoryExportInput {
    /// Limit to an organizational unit, if set.
    #[schemars(with = "Option<String>")]
    pub organizational_unit_id: Option<OrganizationalUnitId>,
    /// Limit to a reporting period, if set.
    #[schemars(with = "Option<String>")]
    pub reporting_period_id: Option<ReportingPeriodId>,
    /// Limit to an activity category, if set.
    #[schemars(with = "Option<String>")]
    pub activity_category_id: Option<ActivityCategoryId>,
    /// Restrict to these inventory-line IDs.
    #[serde(default)]
    #[schemars(with = "Vec<String>")]
    pub measurement_ids: Vec<InventoryLineId>,
    /// Cursor from a previous page, if any.
    pub cursor: Option<String>,
    /// Page size, between 1 and 250.
    #[serde(default = "default_limit")]
    #[schemars(range(min = 1, max = 250))]
    pub limit: u16,
}
/// An inventory-export row. Additional platform-defined columns are preserved.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct InventoryExportRow {
    /// Inventory-line ID.
    #[schemars(with = "String")]
    pub id: InventoryLineId,
    /// Inventory-line description.
    pub description: String,
    /// Inclusive first day.
    #[schemars(schema_with = "crate::temporal_schema::date")]
    pub start_date: Date,
    /// Inclusive last day.
    #[schemars(schema_with = "crate::temporal_schema::date")]
    pub end_date: Date,
    /// Remaining platform-defined export columns.
    #[serde(flatten)]
    pub columns: BTreeMap<String, Value>,
}
/// A cursor-paginated export response.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct InventoryExportPage {
    /// Total number of rows, when the platform provides it.
    pub total: Option<u64>,
    /// Export rows.
    pub items: Vec<InventoryExportRow>,
    /// Cursor for the next page, if available.
    pub next_cursor: Option<String>,
}
/// Company-scoped inventory-export operations.
#[derive(Clone, Copy)]
pub struct InventoryExports<'a> {
    core: &'a ClientCore,
}
impl InventoryExports<'_> {
    /// Fetch one export page.
    /// # Errors
    /// Returns an error for an invalid limit or a failed request.
    pub async fn list(&self, input: &InventoryExportInput) -> Result<InventoryExportPage> {
        if !(1..=250).contains(&input.limit) {
            return Err(Error::InvalidInput {
                message: "limit must be between 1 and 250".into(),
            });
        }
        self.core
            .execute(RequestSpec::new(Method::POST, PATH, None, Some(input)))
            .await
    }
}
impl Client<CompanyScoped> {
    /// Access inventory exports.
    #[must_use]
    pub fn inventory_exports(&self) -> InventoryExports<'_> {
        InventoryExports { core: self.core() }
    }
}
