//! Inventory-line CRUD with CAD's dynamic filter/query contract.

mod measurement;
mod query;

#[cfg(test)]
mod tests;

#[doc(inline)]
pub use measurement::{
    ActivityCategoryType, DateGranularity, EmissionDetails, EnergyBasis, EnergyCarrier,
    EnergyOrigin, EntityStatus, Formula, FormulaTermScalar, FormulaTermValue, FormulaType,
    GreenhouseGasSplit, GreenhouseGasesCache, InventoryBulkPatch, InventoryBulkPatchItem,
    InventoryLine, InventoryLineCounts, InventoryLineCreate, InventoryLinePatch, InventoryListLine,
    InventoryPage, InventoryStatusResult, InventoryStatusUpdate, InventoryWarningType,
    LifecycleCache, LifecycleCacheStage, Measurement, MeasurementWithProps,
    OptionMeasurementAssociation, RemoveStatusInput, SelectionSource, SourceInfo, StatusCode,
};
#[doc(inline)]
pub use query::{
    InventoryFilter, InventoryFilterOperator, InventoryListParams, InventoryPageNumber,
    InventoryPageSize, InventoryPaginationError, InventoryQueryParseError, InventorySort,
    InventorySortDirection,
};

use crate::{
    Client, CompanyScoped, Result, client::ClientCore, domains::DeleteResult, ids::InventoryLineId,
};

/// Inventory-line IDs for attachment and comment counts.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct InventoryLineIds {
    /// IDs to count.
    #[schemars(with = "Vec<String>")]
    pub measurement_ids: Vec<InventoryLineId>,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct MeasurementUpdateWire<'a> {
    id: InventoryLineId,
    #[serde(flatten)]
    input: &'a InventoryLineCreate,
}
#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
#[allow(clippy::option_option)]
struct InventoryPatchWire<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    measurement: Option<Option<MeasurementUpdateWire<'a>>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    custom_fields: &'a Option<Option<Vec<OptionMeasurementAssociation>>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    formula_term_values: &'a Option<Option<Vec<FormulaTermValue>>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    validate_input: Option<bool>,
}
impl<'a> InventoryPatchWire<'a> {
    fn new(id: InventoryLineId, input: &'a InventoryLinePatch) -> Self {
        Self {
            measurement: input.measurement.as_ref().map(|value| {
                value
                    .as_ref()
                    .map(|input| MeasurementUpdateWire { id, input })
            }),
            custom_fields: &input.custom_fields,
            formula_term_values: &input.formula_term_values,
            validate_input: input.validate_input,
        }
    }
}

/// Inventory-line operations.
#[derive(Clone, Copy)]
pub struct InventoryLines<'client> {
    core: &'client ClientCore,
}

impl<'client> InventoryLines<'client> {
    const fn new(core: &'client ClientCore) -> Self {
        Self { core }
    }

    /// Lists inventory lines using typed pagination and dynamic filters.
    ///
    /// # Errors
    ///
    /// Returns [`crate::Error`] for transport, protocol, authentication, or API failures.
    pub async fn list(&self, params: &InventoryListParams) -> Result<InventoryPage> {
        self.core.execute(requests::list(params)).await
    }

    /// Gets one inventory line.
    ///
    /// # Errors
    ///
    /// Returns [`crate::Error`] for transport, protocol, authentication, or API failures.
    pub async fn get(&self, id: InventoryLineId) -> Result<InventoryLine> {
        self.core.execute(requests::get(id)).await
    }

    /// Creates one inventory line.
    ///
    /// # Errors
    ///
    /// Returns [`crate::Error`] for transport, protocol, authentication, or API failures.
    pub async fn create(&self, input: &InventoryLineCreate) -> Result<InventoryLine> {
        self.core.execute(requests::create(input)).await
    }

    /// Applies a partial update, preserving missing versus explicit-null JSON fields.
    ///
    /// # Errors
    ///
    /// Returns [`crate::Error`] for transport, protocol, authentication, or API failures.
    pub async fn patch(
        &self,
        id: InventoryLineId,
        changes: &InventoryLinePatch,
    ) -> Result<InventoryLine> {
        self.core.execute(requests::patch(id, changes)).await
    }

    /// Reactivate a soft-deleted inventory line.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn reactivate(&self, id: InventoryLineId) -> Result<InventoryLine> {
        self.core.execute(requests::reactivate(id)).await
    }
    /// Duplicate an inventory line.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn duplicate(&self, id: InventoryLineId) -> Result<InventoryLine> {
        self.core.execute(requests::duplicate(id)).await
    }
    /// Remove status code 2 from an inventory line.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn remove_status(&self, id: InventoryLineId) -> Result<InventoryLine> {
        self.core.execute(requests::remove_status(id)).await
    }
    /// Apply inventory-line patches to a set of IDs.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn patch_batch(&self, input: &InventoryBulkPatch) -> Result<Vec<InventoryLine>> {
        self.core.execute(requests::patch_batch(input)).await
    }
    /// Change the status of selected inventory lines.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn update_status(
        &self,
        input: &InventoryStatusUpdate,
    ) -> Result<InventoryStatusResult> {
        self.core.execute(requests::update_status(input)).await
    }
    /// Read emission details for an inventory line.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn emission_details(&self, id: InventoryLineId) -> Result<EmissionDetails> {
        self.core.execute(requests::emission_details(id)).await
    }
    /// Read life-cycle cache for an inventory line.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn lifecycle_cache(&self, id: InventoryLineId) -> Result<LifecycleCache> {
        self.core.execute(requests::lifecycle_cache(id)).await
    }
    /// Count attachments and comments for inventory lines.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn counts(&self, input: &InventoryLineIds) -> Result<Vec<InventoryLineCounts>> {
        self.core.execute(requests::counts(input)).await
    }
    /// List available measurement formulas.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn formulas(&self) -> Result<Vec<Formula>> {
        self.core.execute(requests::formulas()).await
    }

    /// Soft-deletes one inventory line.
    ///
    /// # Errors
    ///
    /// Returns [`crate::Error`] for transport, protocol, authentication, or API failures.
    pub async fn delete(&self, id: InventoryLineId) -> Result<DeleteResult<InventoryLineId>> {
        self.core.execute(requests::delete(id)).await
    }
}

impl Client<CompanyScoped> {
    /// Accesses inventory-line operations.
    #[must_use]
    pub fn inventory_lines(&self) -> InventoryLines<'_> {
        InventoryLines::new(self.core())
    }
}

mod requests {
    use reqwest::Method;

    use crate::{domains::DeleteResult, ids::InventoryLineId, protocol::RequestSpec};

    use super::{
        InventoryLineIds, InventoryPatchWire,
        measurement::{
            EmissionDetails, Formula, InventoryBulkPatch, InventoryLine, InventoryLineCounts,
            InventoryLineCreate, InventoryLinePatch, InventoryPage, InventoryStatusResult,
            InventoryStatusUpdate, LifecycleCache, RemoveStatusInput, StatusCode,
        },
        query::InventoryListParams,
    };

    pub(super) const INVENTORY_LINES_PATH: &str = "/api/measurements/v1/inventory-lines";

    pub(super) fn list(params: &InventoryListParams) -> RequestSpec<(), InventoryPage> {
        RequestSpec::new(
            Method::GET,
            INVENTORY_LINES_PATH,
            Some(params.query()),
            None,
        )
    }

    pub(super) fn get(id: InventoryLineId) -> RequestSpec<(), InventoryLine> {
        RequestSpec::new(
            Method::GET,
            format!("{INVENTORY_LINES_PATH}/{id}"),
            None,
            None,
        )
    }

    pub(super) fn create(
        input: &InventoryLineCreate,
    ) -> RequestSpec<&InventoryLineCreate, InventoryLine> {
        RequestSpec::new(Method::POST, INVENTORY_LINES_PATH, None, Some(input))
    }

    pub(super) fn patch(
        id: InventoryLineId,
        changes: &InventoryLinePatch,
    ) -> RequestSpec<InventoryPatchWire<'_>, InventoryLine> {
        RequestSpec::new(
            Method::PATCH,
            format!("{INVENTORY_LINES_PATH}/{id}"),
            None,
            Some(InventoryPatchWire::new(id, changes)),
        )
    }

    pub(super) fn delete(id: InventoryLineId) -> RequestSpec<(), DeleteResult<InventoryLineId>> {
        RequestSpec::new(
            Method::DELETE,
            format!("{INVENTORY_LINES_PATH}/{id}"),
            None,
            None,
        )
    }
    pub(super) fn reactivate(id: InventoryLineId) -> RequestSpec<(), InventoryLine> {
        RequestSpec::new(
            Method::PATCH,
            format!("{INVENTORY_LINES_PATH}/{id}/reactivate"),
            None,
            None,
        )
    }
    pub(super) fn duplicate(id: InventoryLineId) -> RequestSpec<(), InventoryLine> {
        RequestSpec::new(
            Method::POST,
            format!("{INVENTORY_LINES_PATH}/{id}/duplicate"),
            None,
            None,
        )
    }
    pub(super) fn remove_status(
        id: InventoryLineId,
    ) -> RequestSpec<RemoveStatusInput, InventoryLine> {
        RequestSpec::new(
            Method::PUT,
            format!("{INVENTORY_LINES_PATH}/{id}/remove-status"),
            None,
            Some(RemoveStatusInput {
                entity: StatusCode::Code2,
            }),
        )
    }
    pub(super) fn patch_batch(
        input: &InventoryBulkPatch,
    ) -> RequestSpec<&InventoryBulkPatch, Vec<InventoryLine>> {
        RequestSpec::new(Method::PATCH, INVENTORY_LINES_PATH, None, Some(input))
    }
    pub(super) fn update_status(
        input: &InventoryStatusUpdate,
    ) -> RequestSpec<&InventoryStatusUpdate, InventoryStatusResult> {
        RequestSpec::new(
            Method::POST,
            "/api/measurements/v2/inventory-lines/update-status",
            None,
            Some(input),
        )
    }
    pub(super) fn emission_details(id: InventoryLineId) -> RequestSpec<(), EmissionDetails> {
        RequestSpec::new(
            Method::GET,
            format!("{INVENTORY_LINES_PATH}/{id}/emission-details"),
            None,
            None,
        )
    }
    pub(super) fn lifecycle_cache(id: InventoryLineId) -> RequestSpec<(), LifecycleCache> {
        RequestSpec::new(
            Method::GET,
            format!("{INVENTORY_LINES_PATH}/{id}/lifecycle-cache"),
            None,
            None,
        )
    }
    pub(super) fn counts(
        input: &InventoryLineIds,
    ) -> RequestSpec<&InventoryLineIds, Vec<InventoryLineCounts>> {
        RequestSpec::new(
            Method::POST,
            format!("{INVENTORY_LINES_PATH}/count-attachments-comments"),
            None,
            Some(input),
        )
    }
    pub(super) fn formulas() -> RequestSpec<(), Vec<Formula>> {
        RequestSpec::new(Method::GET, "/api/measurements/v1/formulas", None, None)
    }
}
