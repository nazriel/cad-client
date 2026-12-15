//! Company business metrics and metric values.
use crate::{
    Client, CompanyScoped, Error, Result,
    client::ClientCore,
    domains::DeleteResult,
    ids::{
        BusinessMetricId, BusinessMetricValueId, OrganizationalUnitId, ReportingPeriodId, UnitId,
    },
    protocol::RequestSpec,
};
use jiff::civil::Date;
use reqwest::Method;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Date resolution of a metric value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum DateGranularity {
    Year,
    Month,
    Day,
}
/// Lifecycle status of a metric value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum MetricValueStatus {
    Draft,
    Active,
    Deleted,
}
/// Metric fields accepted on create and update.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct BusinessMetricInput {
    /// Metric name, at most 128 characters.
    #[schemars(length(max = 128))]
    pub name: String,
    /// Unit of measurement, if set.
    #[schemars(with = "Option<String>")]
    pub unit_id: Option<UnitId>,
}
/// A business metric returned by the platform.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct BusinessMetric {
    /// Metric ID.
    #[schemars(with = "String")]
    pub id: BusinessMetricId,
    /// Metric name.
    #[schemars(length(max = 128))]
    pub name: String,
    /// Unit of measurement, if set.
    #[schemars(with = "Option<String>")]
    pub unit_id: Option<UnitId>,
    /// Whether values exist for this metric.
    pub has_business_metric_values: bool,
}
macro_rules! metric_value_fields {
    ($name:ident, $($extra:tt)*) => {
        #[doc=concat!("Business metric value ",stringify!($name),".")]
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
        #[serde(rename_all="camelCase" $($extra)*)]
        pub struct $name {
            /// Inclusive first day.
            #[schemars(schema_with = "crate::temporal_schema::date")]
            pub start_date:Date,
            /// Inclusive last day.
            #[schemars(schema_with = "crate::temporal_schema::date")]
            pub end_date:Date,
            /// Whether displayed as a range.
            pub show_as_range:bool,
            /// Date resolution.
            pub date_granularity:DateGranularity,
            /// Metric, if assigned.
            #[schemars(with="Option<String>")] pub business_metric_id:Option<BusinessMetricId>,
            /// Reporting period.
            #[schemars(with="String")] pub reporting_period_id:ReportingPeriodId,
            /// Organizational unit.
            #[schemars(with="String")] pub organizational_unit_id:OrganizationalUnitId,
            /// Measured value, if available.
            pub value:Option<f64>,
            /// Description, at most 128 characters.
            #[schemars(length(max=128))] pub description:String,
        }
    };
}
metric_value_fields!(BusinessMetricValueInput, , deny_unknown_fields);
/// A business metric value returned by the platform.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct BusinessMetricValue {
    /// Metric value ID.
    #[schemars(with = "String")]
    pub id: BusinessMetricValueId,
    /// Inclusive first day.
    #[schemars(schema_with = "crate::temporal_schema::date")]
    pub start_date: Date,
    /// Inclusive last day.
    #[schemars(schema_with = "crate::temporal_schema::date")]
    pub end_date: Date,
    /// Whether displayed as a range.
    pub show_as_range: bool,
    /// Date resolution.
    pub date_granularity: DateGranularity,
    /// Metric, if assigned.
    #[schemars(with = "Option<String>")]
    pub business_metric_id: Option<BusinessMetricId>,
    /// Reporting period.
    #[schemars(with = "String")]
    pub reporting_period_id: ReportingPeriodId,
    /// Organizational unit.
    #[schemars(with = "String")]
    pub organizational_unit_id: OrganizationalUnitId,
    /// Measured value, if available.
    pub value: Option<f64>,
    /// Description.
    #[schemars(length(max = 128))]
    pub description: String,
}
/// One page of metric values.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct BusinessMetricValuesPage {
    /// Total number of values.
    pub total: u64,
    /// Values in this page.
    pub items: Vec<BusinessMetricValue>,
    /// One-based page number.
    pub page: u64,
    /// Page size.
    pub limit: u64,
}
#[derive(Serialize)]
struct UpdateWire<'a, I, T> {
    id: I,
    #[serde(flatten)]
    input: &'a T,
}
#[derive(Serialize)]
struct StatusWire {
    status: MetricValueStatus,
}
const METRICS: &str = "/api/business-metrics/v1/business-metrics";
const VALUES: &str = "/api/business-metrics/v1/business-metric-values";
fn validate_text(value: &str, label: &str) -> Result<()> {
    if value.chars().count() > 128 {
        Err(Error::InvalidInput {
            message: format!("{label} must contain at most 128 characters"),
        })
    } else {
        Ok(())
    }
}
fn validate_value(input: &BusinessMetricValueInput) -> Result<()> {
    validate_text(&input.description, "description")?;
    if input.value.is_some_and(|value| !value.is_finite()) {
        return Err(Error::InvalidInput {
            message: "value must be finite".into(),
        });
    }
    Ok(())
}
/// Company-scoped business metric operations.
#[derive(Clone, Copy)]
pub struct BusinessMetrics<'a> {
    core: &'a ClientCore,
}
impl BusinessMetrics<'_> {
    /// List metrics.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn list(&self) -> Result<Vec<BusinessMetric>> {
        self.core
            .execute(RequestSpec::<(), Vec<BusinessMetric>>::new(
                Method::GET,
                METRICS,
                None,
                None,
            ))
            .await
    }
    /// Get a metric by ID.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn get(&self, id: BusinessMetricId) -> Result<BusinessMetric> {
        self.core
            .execute(RequestSpec::<(), BusinessMetric>::new(
                Method::GET,
                format!("{METRICS}/{id}"),
                None,
                None,
            ))
            .await
    }
    /// Create a metric.
    /// # Errors
    /// Returns an error for invalid input or a failed request.
    pub async fn create(&self, input: &BusinessMetricInput) -> Result<BusinessMetric> {
        validate_text(&input.name, "name")?;
        self.core
            .execute(RequestSpec::new(Method::POST, METRICS, None, Some(input)))
            .await
    }
    /// Update a metric.
    /// # Errors
    /// Returns an error for invalid input or a failed request.
    pub async fn update(
        &self,
        id: BusinessMetricId,
        input: &BusinessMetricInput,
    ) -> Result<BusinessMetric> {
        validate_text(&input.name, "name")?;
        self.core
            .execute(RequestSpec::new(
                Method::PUT,
                format!("{METRICS}/{id}"),
                None,
                Some(UpdateWire { id, input }),
            ))
            .await
    }
    /// Delete a metric.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn delete(&self, id: BusinessMetricId) -> Result<DeleteResult<BusinessMetricId>> {
        self.core
            .execute(RequestSpec::<(), DeleteResult<BusinessMetricId>>::new(
                Method::DELETE,
                format!("{METRICS}/{id}"),
                None,
                None,
            ))
            .await
    }
}
/// Company-scoped business metric value operations.
#[derive(Clone, Copy)]
pub struct BusinessMetricValues<'a> {
    core: &'a ClientCore,
}
impl BusinessMetricValues<'_> {
    /// List a page of metric values with optional platform-native ordering.
    /// # Errors
    /// Returns an error for invalid paging or a failed request.
    pub async fn list(
        &self,
        page: u64,
        limit: u64,
        order: Option<&str>,
    ) -> Result<BusinessMetricValuesPage> {
        if page == 0 || !(1..=250).contains(&limit) {
            return Err(Error::InvalidInput {
                message: "page must be positive and limit must be between 1 and 250".into(),
            });
        }
        let mut query = vec![
            ("page".into(), page.to_string()),
            ("limit".into(), limit.to_string()),
        ];
        if let Some(order) = order {
            query.push(("order".into(), order.into()));
        }
        self.core
            .execute(RequestSpec::<(), BusinessMetricValuesPage>::new(
                Method::GET,
                VALUES,
                Some(query),
                None,
            ))
            .await
    }
    /// Get a metric value by ID.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn get(&self, id: BusinessMetricValueId) -> Result<BusinessMetricValue> {
        self.core
            .execute(RequestSpec::<(), BusinessMetricValue>::new(
                Method::GET,
                format!("{VALUES}/{id}"),
                None,
                None,
            ))
            .await
    }
    /// Create a metric value.
    /// # Errors
    /// Returns an error for invalid input or a failed request.
    pub async fn create(&self, input: &BusinessMetricValueInput) -> Result<BusinessMetricValue> {
        validate_value(input)?;
        self.core
            .execute(RequestSpec::new(Method::POST, VALUES, None, Some(input)))
            .await
    }
    /// Update a metric value.
    /// # Errors
    /// Returns an error for invalid input or a failed request.
    pub async fn update(
        &self,
        id: BusinessMetricValueId,
        input: &BusinessMetricValueInput,
    ) -> Result<BusinessMetricValue> {
        validate_value(input)?;
        self.core
            .execute(RequestSpec::new(
                Method::PUT,
                format!("{VALUES}/{id}"),
                None,
                Some(UpdateWire { id, input }),
            ))
            .await
    }
    /// Delete a metric value.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn delete(
        &self,
        id: BusinessMetricValueId,
    ) -> Result<DeleteResult<BusinessMetricValueId>> {
        self.core
            .execute(RequestSpec::<(), DeleteResult<BusinessMetricValueId>>::new(
                Method::DELETE,
                format!("{VALUES}/{id}"),
                None,
                None,
            ))
            .await
    }
    /// Duplicate a metric value.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn duplicate(&self, id: BusinessMetricValueId) -> Result<BusinessMetricValue> {
        self.core
            .execute(RequestSpec::<(), BusinessMetricValue>::new(
                Method::POST,
                format!("{VALUES}/{id}/duplicate"),
                None,
                None,
            ))
            .await
    }
    /// Change a metric value's lifecycle status.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn set_status(
        &self,
        id: BusinessMetricValueId,
        status: MetricValueStatus,
    ) -> Result<BusinessMetricValue> {
        self.core
            .execute(RequestSpec::new(
                Method::PUT,
                format!("{VALUES}/{id}/status"),
                None,
                Some(StatusWire { status }),
            ))
            .await
    }
}
impl Client<CompanyScoped> {
    /// Access business metrics.
    #[must_use]
    pub fn business_metrics(&self) -> BusinessMetrics<'_> {
        BusinessMetrics { core: self.core() }
    }
    /// Access business metric values.
    #[must_use]
    pub fn business_metric_values(&self) -> BusinessMetricValues<'_> {
        BusinessMetricValues { core: self.core() }
    }
}
#[cfg(test)]
mod tests;
