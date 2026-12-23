//! Company-scoped data request items.

use crate::{
    Client, CompanyScoped, Result,
    client::ClientCore,
    domains::{
        DeleteResult,
        inventory_lines::{EntityStatus, SelectionSource},
    },
    ids::{
        ActivityCategoryId, DatasetVersionId, DocumentId, OrganizationalUnitId, ReportingPeriodId,
        RequestItemId, SelectionId,
    },
    protocol::RequestSpec,
};
use jiff::civil::Date;
use reqwest::Method;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

const ITEMS: &str = "/api/requests/v1/request-items";
const COUNTS: &str = "/api/requests/v1/request-item-status-count";

/// Status of a data request.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum RequestItemStatus {
    Draft,
    Pending,
    AwaitingImport,
    Done,
}
/// Template used by a data request.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum TemplateType {
    #[default]
    TemplateWithDatasetValidation,
    TemplateWithoutDatasetValidation,
    CustomTemplate,
    NoTemplate,
}

/// Editable request-item fields.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RequestItemInput {
    #[schemars(with = "String")]
    pub organizational_unit_id: OrganizationalUnitId,
    #[schemars(with = "String")]
    pub reporting_period_id: ReportingPeriodId,
    pub item_number: u64,
    pub description: String,
    pub email_body: String,
    pub request_item_status: RequestItemStatus,
    #[schemars(schema_with = "crate::temporal_schema::date")]
    pub request_deadline: Date,
    #[serde(default)]
    pub template_type: TemplateType,
    #[schemars(with = "Option<String>")]
    pub template_document_id: Option<DocumentId>,
    #[schemars(with = "Option<String>")]
    pub source_request_item_id: Option<RequestItemId>,
    pub emails: Vec<String>,
    #[schemars(with = "Option<String>")]
    pub activity_category_id: Option<ActivityCategoryId>,
    #[schemars(with = "Option<String>")]
    pub dataset_version_id: Option<DatasetVersionId>,
}
/// A request item returned by the service.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct RequestItem {
    #[serde(flatten)]
    pub fields: RequestItemInput,
    #[schemars(with = "String")]
    pub id: RequestItemId,
    pub data_landing_page_token: Option<String>,
    pub is_default_email_body: bool,
    #[schemars(with = "Option<String>")]
    pub data_document_id: Option<DocumentId>,
}
/// A page of request items.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct RequestPage {
    pub total: u64,
    pub items: Vec<RequestItem>,
    pub page: u32,
    pub limit: u32,
}
/// Counts for each request workflow status.
#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE", default)]
pub struct RequestStatusCount {
    pub draft: u64,
    pub pending: u64,
    pub awaiting_import: u64,
    pub done: u64,
}
/// Request IDs whose comments and attachments should be counted.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CountInput {
    #[schemars(with = "Vec<String>")]
    pub request_item_ids: Vec<RequestItemId>,
}
/// Comment and attachment counts for one request.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct AttachmentCommentCount {
    #[schemars(with = "String")]
    pub id: RequestItemId,
    pub count_attachments: i64,
    pub count_comments: i64,
}
/// Parameters for generating request items.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AutogenerateInput {
    #[schemars(with = "String")]
    pub reporting_period_id: ReportingPeriodId,
    pub keep_old_items: bool,
    #[serde(default)]
    pub all_location_specific: bool,
}
/// Status change for one request.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct StatusInput {
    pub status: EntityStatus,
}
/// A batch status change.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct BatchStatusInput {
    pub source: SelectionSource,
    pub status: EntityStatus,
    #[schemars(with = "Option<String>")]
    pub selection_id: Option<SelectionId>,
    #[schemars(with = "Option<Vec<String>>")]
    pub ids: Option<Vec<RequestItemId>>,
    #[schemars(with = "Option<String>")]
    pub reporting_period_id: Option<ReportingPeriodId>,
}
/// Result of a batch status change.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct BatchStatusResult {
    #[schemars(with = "String")]
    pub selection_id: SelectionId,
    pub count: i64,
    pub status: EntityStatus,
}
/// Replacement template document, or null to clear it.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TemplateDocumentInput {
    #[schemars(with = "Option<String>")]
    pub template_document_id: Option<DocumentId>,
}

#[derive(Serialize)]
struct UpdateBody<'a> {
    #[serde(flatten)]
    input: &'a RequestItemInput,
    id: RequestItemId,
}
fn request<B, T>(
    method: Method,
    path: impl Into<std::borrow::Cow<'static, str>>,
    query: Option<Vec<(String, String)>>,
    body: Option<B>,
) -> RequestSpec<B, T> {
    RequestSpec::new(method, path, query, body)
}

/// Company request-item operations.
#[derive(Clone, Copy)]
pub struct Requests<'a> {
    core: &'a ClientCore,
}
impl Requests<'_> {
    /// List one page of request items.
    /// # Errors
    /// Returns an error for invalid pagination or a failed request.
    pub async fn list(&self, page: u32, limit: u32, order: Option<&str>) -> Result<RequestPage> {
        if page == 0 || !(1..=250).contains(&limit) {
            return Err(crate::Error::InvalidInput {
                message: "page must be positive and limit must be between 1 and 250".into(),
            });
        }
        let mut query = vec![
            ("page".into(), page.to_string()),
            ("limit".into(), limit.to_string()),
        ];
        if let Some(value) = order {
            query.push(("order".into(), value.into()));
        }
        self.core
            .execute(request::<(), _>(Method::GET, ITEMS, Some(query), None))
            .await
    }
    /// Read a request item.
    /// # Errors
    /// Returns an error if the request fails.
    pub async fn get(&self, id: RequestItemId) -> Result<RequestItem> {
        self.core
            .execute(request::<(), _>(
                Method::GET,
                format!("{ITEMS}/{id}"),
                None,
                None,
            ))
            .await
    }
    /// Create a request item.
    /// # Errors
    /// Returns an error if the request fails.
    pub async fn create(&self, input: &RequestItemInput) -> Result<RequestItem> {
        self.core
            .execute(request(Method::POST, ITEMS, None, Some(input)))
            .await
    }
    /// Replace a request item's editable fields.
    /// # Errors
    /// Returns an error if the request fails.
    pub async fn update(&self, id: RequestItemId, input: &RequestItemInput) -> Result<RequestItem> {
        self.core
            .execute(request(
                Method::PUT,
                format!("{ITEMS}/{id}"),
                None,
                Some(UpdateBody { input, id }),
            ))
            .await
    }
    /// Delete a request item.
    /// # Errors
    /// Returns an error if the request fails.
    pub async fn delete(&self, id: RequestItemId) -> Result<DeleteResult<RequestItemId>> {
        self.core
            .execute(request::<(), _>(
                Method::DELETE,
                format!("{ITEMS}/{id}"),
                None,
                None,
            ))
            .await
    }
    /// Read the rendered email preview as HTML text.
    /// # Errors
    /// Returns an error if the request fails or the preview is not UTF-8.
    pub async fn email_preview(&self, id: RequestItemId) -> Result<String> {
        let bytes = self
            .core
            .execute_bytes(request::<(), _>(
                Method::GET,
                format!("{ITEMS}/{id}/email-preview"),
                None,
                None,
            ))
            .await?;
        String::from_utf8(bytes).map_err(|_| crate::Error::protocol("email preview is not UTF-8"))
    }
    /// Send the request's emails.
    /// # Errors
    /// Returns an error if the request fails.
    pub async fn send_emails(&self, id: RequestItemId) -> Result<RequestItem> {
        self.core
            .execute(request::<(), _>(
                Method::PUT,
                format!("{ITEMS}/{id}/send-emails"),
                None,
                None,
            ))
            .await
    }
    /// Set a request's entity status.
    /// # Errors
    /// Returns an error if the request fails.
    pub async fn set_status(&self, id: RequestItemId, input: &StatusInput) -> Result<RequestItem> {
        self.core
            .execute(request(
                Method::PUT,
                format!("{ITEMS}/{id}/status"),
                None,
                Some(input),
            ))
            .await
    }
    /// Set or clear the request's template document.
    /// # Errors
    /// Returns an error if the request fails.
    pub async fn set_template(
        &self,
        id: RequestItemId,
        input: &TemplateDocumentInput,
    ) -> Result<RequestItem> {
        self.core
            .execute(request(
                Method::PATCH,
                format!("{ITEMS}/{id}/template-document"),
                None,
                Some(input),
            ))
            .await
    }
    /// Count comments and attachments for request items.
    /// # Errors
    /// Returns an error if the request fails.
    pub async fn counts(&self, input: &CountInput) -> Result<Vec<AttachmentCommentCount>> {
        self.core
            .execute(request(
                Method::POST,
                format!("{ITEMS}/count-attachments-comments"),
                None,
                Some(input),
            ))
            .await
    }
    /// Automatically generate request items.
    /// # Errors
    /// Returns an error if the request fails.
    pub async fn autogenerate(&self, input: &AutogenerateInput) -> Result<serde_json::Value> {
        self.core
            .execute(request(
                Method::POST,
                format!("{ITEMS}/autogenerate"),
                None,
                Some(input),
            ))
            .await
    }
    /// Set entity status for selected request items.
    /// # Errors
    /// Returns an error if the request fails.
    pub async fn set_status_batch(&self, input: &BatchStatusInput) -> Result<BatchStatusResult> {
        self.core
            .execute(request(
                Method::POST,
                format!("{ITEMS}/update-status"),
                None,
                Some(input),
            ))
            .await
    }
    /// Count request workflow statuses in a reporting period.
    /// # Errors
    /// Returns an error if the request fails.
    pub async fn status_counts(&self, period: ReportingPeriodId) -> Result<RequestStatusCount> {
        self.core
            .execute(request::<(), _>(
                Method::GET,
                COUNTS,
                Some(vec![(
                    "reportingPeriodId_equals".into(),
                    period.to_string(),
                )]),
                None,
            ))
            .await
    }
}
impl Client<CompanyScoped> {
    /// Access request-item operations.
    #[must_use]
    pub fn requests(&self) -> Requests<'_> {
        Requests { core: self.core() }
    }
}
#[cfg(test)]
mod tests;
