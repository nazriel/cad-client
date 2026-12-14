//! Products, allocation keys and inventory-line allocations.
use crate::{
    Client, CompanyScoped, Error, Result,
    client::ClientCore,
    ids::{AllocationKeyId, InventoryLineId, ProductId, UnitId},
    protocol::RequestSpec,
};
use reqwest::Method;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Product fields supplied on create or replacement.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ProductInput {
    /// Product label.
    pub label: Option<String>,
    /// Product description.
    pub description: Option<String>,
    /// Gross output.
    pub gross_output: Option<f64>,
    /// Gross output unit.
    #[schemars(with = "Option<String>")]
    pub gross_output_unit_id: Option<UnitId>,
    /// Product price.
    pub price: Option<f64>,
    /// Price unit.
    #[schemars(with = "Option<String>")]
    pub price_unit_id: Option<UnitId>,
}
impl ProductInput {
    fn validate(&self) -> Result<()> {
        if [self.gross_output, self.price]
            .into_iter()
            .flatten()
            .any(|v| !v.is_finite() || v <= 0.0)
        {
            return Err(Error::InvalidInput {
                message: "grossOutput and price must be positive finite numbers when supplied"
                    .into(),
            });
        }
        Ok(())
    }
}
/// Product returned by the platform.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct Product {
    /// Product ID.
    #[schemars(with = "String")]
    pub id: ProductId,
    /// Product fields.
    #[serde(flatten)]
    pub input: ProductInput,
}
/// Lifecycle status.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum EntityStatus {
    /// Draft.
    Draft,
    /// Active.
    Active,
    /// Deleted.
    Deleted,
}
/// A product lifecycle stage.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum LifecycleStage {
    /// Distribution and storage.
    DistributionAndStorage,
    /// End of life.
    EndOfLife,
    /// Material acquisition and preprocessing.
    MaterialAcquisitionAndPreProcessing,
    /// Production.
    Production,
    /// Unassigned.
    Unassigned,
    /// Use.
    Use,
}
/// A page of products.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct ProductsPage {
    /// Total count.
    pub count: u64,
    /// Products.
    pub products: Vec<Product>,
}
/// Product statistics.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct ProductStats {
    /// Product ID.
    #[schemars(with = "String")]
    pub id: ProductId,
    /// Allocation-key count.
    pub count_allocation_keys: u64,
    /// Comment count.
    pub count_comments: u64,
    /// Attachment count.
    pub count_attachments: u64,
}
/// Product statistics page.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct ProductStatsPage {
    /// Total count.
    pub count: u64,
    /// Statistics.
    pub product_allocation_key_stats: Vec<ProductStats>,
}
/// Allocation-key creation fields.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AllocationKeyCreate {
    /// Label.
    pub label: String,
    /// Description.
    pub description: String,
}
/// A product association in an allocation key.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct AllocationKeyAssociation {
    /// Product ID.
    #[schemars(with = "String")]
    pub product_id: ProductId,
    /// Allocation key ID.
    #[schemars(with = "String")]
    pub allocation_key_id: AllocationKeyId,
    /// Allocation percentage.
    pub percentage: Option<f64>,
}
/// An allocation key.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct AllocationKey {
    /// ID.
    #[schemars(with = "String")]
    pub id: AllocationKeyId,
    /// Label.
    pub label: String,
    /// Description.
    pub description: String,
    /// Product associations.
    pub allocation_key_product_associations: Vec<AllocationKeyAssociation>,
    /// Unallocated percentage.
    pub unallocated_percentage: f64,
}
/// Allocation-key replacement fields.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AllocationKeyUpdate {
    /// Label.
    pub label: String,
    /// Description.
    pub description: String,
    /// Product associations.
    pub allocation_key_product_associations: Vec<AllocationKeyAssociationInput>,
}
/// Product and percentage to associate with an allocation key.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AllocationKeyAssociationInput {
    /// Product ID.
    #[schemars(with = "String")]
    pub product_id: ProductId,
    /// Allocation percentage.
    pub percentage: Option<f64>,
}
/// Allocation-key page.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct AllocationKeysPage {
    /// Total count.
    pub count: u64,
    /// Allocation keys.
    pub allocation_keys: Vec<AllocationKey>,
}
/// Allocation-key statistics.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct AllocationKeyStats {
    /// ID.
    #[schemars(with = "String")]
    pub id: AllocationKeyId,
    /// Measurement count.
    pub count_measurement: u64,
    /// Comment count.
    pub count_comments: u64,
    /// Attachment count.
    pub count_attachments: u64,
}
/// Allocation-key statistics page.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct AllocationKeyStatsPage {
    /// Total count.
    pub count: u64,
    /// Statistics.
    pub allocation_key_stats: Vec<AllocationKeyStats>,
}
/// Product allocation on an inventory line.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct InventoryAllocation {
    /// Inventory line ID.
    #[schemars(with = "String")]
    pub measurement_id: InventoryLineId,
    /// Life-cycle stage.
    pub lifecycle_stage: Option<LifecycleStage>,
    /// Allocation key.
    #[schemars(with = "Option<String>")]
    pub allocation_key_id: Option<AllocationKeyId>,
}
/// Complete replacement of an inventory line's allocation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct InventoryAllocationInput {
    /// Life-cycle stage.
    pub lifecycle_stage: Option<LifecycleStage>,
    /// Allocation key.
    #[schemars(with = "Option<String>")]
    pub allocation_key_id: Option<AllocationKeyId>,
}
#[allow(clippy::option_option)]
fn present<'de, D, T>(deserializer: D) -> std::result::Result<Option<Option<T>>, D::Error>
where
    D: serde::Deserializer<'de>,
    T: Deserialize<'de>,
{
    Option::<T>::deserialize(deserializer).map(Some)
}
/// Partial allocation update: omitted fields remain unchanged and null clears them.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct InventoryAllocationPatch {
    /// Replace or clear the life-cycle stage.
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub lifecycle_stage: Option<Option<LifecycleStage>>,
    /// Replace or clear the allocation key.
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    #[schemars(with = "Option<Option<String>>")]
    pub allocation_key_id: Option<Option<AllocationKeyId>>,
}
/// New lifecycle status.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct StatusInput {
    /// Requested status.
    pub status: EntityStatus,
}
/// Status update returned by the platform.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct StatusResult<I> {
    /// ID.
    pub id: I,
    /// Lifecycle status.
    pub status: EntityStatus,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct IdWire<'a, I, T> {
    id: I,
    #[serde(flatten)]
    input: &'a T,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct AllocationUpdateWire<'a> {
    id: AllocationKeyId,
    label: &'a str,
    description: &'a str,
    allocation_key_product_associations: Vec<AllocationKeyAssociation>,
}
impl<'a> AllocationUpdateWire<'a> {
    fn new(id: AllocationKeyId, input: &'a AllocationKeyUpdate) -> Self {
        Self {
            id,
            label: &input.label,
            description: &input.description,
            allocation_key_product_associations: input
                .allocation_key_product_associations
                .iter()
                .map(|a| AllocationKeyAssociation {
                    product_id: a.product_id,
                    allocation_key_id: id,
                    percentage: a.percentage,
                })
                .collect(),
        }
    }
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct StatusWire<I> {
    id: I,
    status: EntityStatus,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct MeasurementWire<'a> {
    measurement_id: InventoryLineId,
    #[serde(flatten)]
    input: &'a InventoryAllocationInput,
}
fn page_query(page: u64, limit: u64, order: Option<&str>) -> Vec<(String, String)> {
    let mut q = vec![
        ("page".into(), page.to_string()),
        ("limit".into(), limit.to_string()),
    ];
    if let Some(o) = order {
        q.push(("order".into(), o.into()));
    }
    q
}
const BASE: &str = "/api/product-footprints/v1";
/// Product-footprint operations for a company.
#[derive(Clone, Copy)]
pub struct ProductFootprints<'a> {
    core: &'a ClientCore,
}
impl ProductFootprints<'_> {
    /// List products.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn products(
        &self,
        page: u64,
        limit: u64,
        order: Option<&str>,
    ) -> Result<ProductsPage> {
        self.core
            .execute(RequestSpec::<(), ProductsPage>::new(
                Method::GET,
                format!("{BASE}/products"),
                Some(page_query(page, limit, order)),
                None,
            ))
            .await
    }
    /// List product statistics.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn product_stats(
        &self,
        page: u64,
        limit: u64,
        order: Option<&str>,
    ) -> Result<ProductStatsPage> {
        self.core
            .execute(RequestSpec::<(), ProductStatsPage>::new(
                Method::GET,
                format!("{BASE}/products/stats"),
                Some(page_query(page, limit, order)),
                None,
            ))
            .await
    }
    /// Create a product.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn create_product(&self, input: &ProductInput) -> Result<Product> {
        input.validate()?;
        self.core
            .execute(RequestSpec::new(
                Method::POST,
                format!("{BASE}/products"),
                None,
                Some(input),
            ))
            .await
    }
    /// Duplicate a product.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn duplicate_product(&self, id: ProductId) -> Result<Product> {
        self.core
            .execute(RequestSpec::<(), Product>::new(
                Method::POST,
                format!("{BASE}/products/{id}/duplicate"),
                None,
                None,
            ))
            .await
    }
    /// Replace a product.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn update_product(&self, id: ProductId, input: &ProductInput) -> Result<Product> {
        input.validate()?;
        self.core
            .execute(RequestSpec::new(
                Method::PUT,
                format!("{BASE}/products/{id}"),
                None,
                Some(IdWire { id, input }),
            ))
            .await
    }
    /// Set product status.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn product_status(
        &self,
        id: ProductId,
        status: EntityStatus,
    ) -> Result<StatusResult<ProductId>> {
        self.core
            .execute(RequestSpec::new(
                Method::PUT,
                format!("{BASE}/products/{id}/status"),
                None,
                Some(StatusWire { id, status }),
            ))
            .await
    }
    /// List allocation keys.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn allocation_keys(
        &self,
        page: u64,
        limit: u64,
        order: Option<&str>,
    ) -> Result<AllocationKeysPage> {
        self.core
            .execute(RequestSpec::<(), AllocationKeysPage>::new(
                Method::GET,
                format!("{BASE}/allocation-keys"),
                Some(page_query(page, limit, order)),
                None,
            ))
            .await
    }
    /// List allocation-key statistics.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn allocation_key_stats(
        &self,
        page: u64,
        limit: u64,
        order: Option<&str>,
    ) -> Result<AllocationKeyStatsPage> {
        self.core
            .execute(RequestSpec::<(), AllocationKeyStatsPage>::new(
                Method::GET,
                format!("{BASE}/allocation-keys/stats"),
                Some(page_query(page, limit, order)),
                None,
            ))
            .await
    }
    /// Create an allocation key.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn create_allocation_key(
        &self,
        input: &AllocationKeyCreate,
    ) -> Result<AllocationKey> {
        self.core
            .execute(RequestSpec::new(
                Method::POST,
                format!("{BASE}/allocation-keys"),
                None,
                Some(input),
            ))
            .await
    }
    /// Duplicate an allocation key.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn duplicate_allocation_key(&self, id: AllocationKeyId) -> Result<AllocationKey> {
        self.core
            .execute(RequestSpec::<(), AllocationKey>::new(
                Method::POST,
                format!("{BASE}/allocation-keys/{id}/duplicate"),
                None,
                None,
            ))
            .await
    }
    /// Replace an allocation key.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn update_allocation_key(
        &self,
        id: AllocationKeyId,
        input: &AllocationKeyUpdate,
    ) -> Result<AllocationKey> {
        self.core
            .execute(RequestSpec::new(
                Method::PUT,
                format!("{BASE}/allocation-keys/{id}"),
                None,
                Some(AllocationUpdateWire::new(id, input)),
            ))
            .await
    }
    /// Set an allocation-key status.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn allocation_key_status(
        &self,
        id: AllocationKeyId,
        status: EntityStatus,
    ) -> Result<StatusResult<AllocationKeyId>> {
        self.core
            .execute(RequestSpec::new(
                Method::PUT,
                format!("{BASE}/allocation-keys/{id}/status"),
                None,
                Some(StatusWire { id, status }),
            ))
            .await
    }
    /// List inventory-line allocations.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn inventory_allocations(
        &self,
        page: u64,
        limit: u64,
        order: Option<&str>,
    ) -> Result<BTreeMap<InventoryLineId, InventoryAllocation>> {
        self.core
            .execute(RequestSpec::<
                (),
                BTreeMap<InventoryLineId, InventoryAllocation>,
            >::new(
                Method::GET,
                format!("{BASE}/inventory-lines"),
                Some(page_query(page, limit, order)),
                None,
            ))
            .await
    }
    /// Partially update an inventory-line allocation.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn patch_inventory_allocation(
        &self,
        id: InventoryLineId,
        input: &InventoryAllocationPatch,
    ) -> Result<InventoryAllocation> {
        self.core
            .execute(RequestSpec::new(
                Method::PATCH,
                format!("{BASE}/inventory-lines/{id}"),
                None,
                Some(input),
            ))
            .await
    }
    /// Replace an inventory-line allocation.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn replace_inventory_allocation(
        &self,
        id: InventoryLineId,
        input: &InventoryAllocationInput,
    ) -> Result<InventoryAllocation> {
        self.core
            .execute(RequestSpec::new(
                Method::PUT,
                format!("{BASE}/inventory-lines/{id}"),
                None,
                Some(MeasurementWire {
                    measurement_id: id,
                    input,
                }),
            ))
            .await
    }
}
impl Client<CompanyScoped> {
    /// Access product-footprint operations.
    #[must_use]
    pub fn product_footprints(&self) -> ProductFootprints<'_> {
        ProductFootprints { core: self.core() }
    }
}
#[cfg(test)]
mod tests;
