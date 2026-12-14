//! Bulk-matching requests, results, and document previews.
mod matching;
use crate::{
    Client, CompanyScoped, Result,
    client::ClientCore,
    ids::{DocumentId, MatchingRequestId, MatchingResultId},
    protocol::RequestSpec,
};
pub use matching::*;
use reqwest::Method;

const REQUESTS: &str = "/api/bulk-matching/v1/matching-requests";
const RESULTS: &str = "/api/bulk-matching/v1/matching-results";
fn request<B, T>(
    method: Method,
    path: impl Into<std::borrow::Cow<'static, str>>,
    query: Option<Vec<(String, String)>>,
    body: Option<B>,
) -> RequestSpec<B, T> {
    RequestSpec::new(method, path, query, body)
}
fn pagination(page: u32, limit: u32, order: Option<&str>) -> Vec<(String, String)> {
    let mut q = vec![
        ("page".into(), page.to_string()),
        ("limit".into(), limit.to_string()),
    ];
    if let Some(order) = order {
        q.push(("order".into(), order.into()));
    }
    q
}
/// A company-scoped bulk-matching service.
#[derive(Clone, Copy)]
pub struct BulkMatching<'a> {
    core: &'a ClientCore,
}
impl BulkMatching<'_> {
    /// List matching requests.
    /// # Errors
    /// Returns an error when the service request fails.
    pub async fn list_requests(
        &self,
        page: u32,
        limit: u32,
        order: Option<&str>,
    ) -> Result<MatchingRequestPage> {
        self.core
            .execute(request::<(), _>(
                Method::GET,
                REQUESTS,
                Some(pagination(page, limit, order)),
                None,
            ))
            .await
    }
    /// Create a matching request for an uploaded document.
    /// # Errors
    /// Returns an error when the service request fails.
    pub async fn create_request(
        &self,
        input: &MatchingRequestCreate,
    ) -> Result<MatchingRequestResponse> {
        self.core
            .execute(request(Method::POST, REQUESTS, None, Some(input)))
            .await
    }
    /// Read a matching request.
    /// # Errors
    /// Returns an error when the service request fails.
    pub async fn get_request(&self, id: MatchingRequestId) -> Result<MatchingRequestResponse> {
        self.core
            .execute(request::<(), _>(
                Method::GET,
                format!("{REQUESTS}/{id}"),
                None,
                None,
            ))
            .await
    }
    /// Update a matching request.
    /// # Errors
    /// Returns an error when the service request fails.
    pub async fn update_request(
        &self,
        id: MatchingRequestId,
        input: &MatchingRequestUpdate,
    ) -> Result<MatchingRequestResponse> {
        self.core
            .execute(request(
                Method::PATCH,
                format!("{REQUESTS}/{id}"),
                None,
                Some(input),
            ))
            .await
    }
    /// Download the matching request's Excel export.
    /// # Errors
    /// Returns an error when the service request fails.
    pub async fn export(&self, id: MatchingRequestId) -> Result<Vec<u8>> {
        self.core
            .execute_bytes(request::<(), _>(
                Method::GET,
                format!("{REQUESTS}/{id}/export"),
                None,
                None,
            ))
            .await
    }
    /// Read matching progress.
    /// # Errors
    /// Returns an error when the service request fails.
    pub async fn tracking(&self, id: MatchingRequestId) -> Result<MatchingRequestTrackingResponse> {
        self.core
            .execute(request::<(), _>(
                Method::GET,
                format!("{REQUESTS}/{id}/tracking"),
                None,
                None,
            ))
            .await
    }
    /// Inspect a matching request's source file.
    /// # Errors
    /// Returns an error when the service request fails.
    pub async fn inspect(&self, id: MatchingRequestId) -> Result<MatchingRequestResponse> {
        self.core
            .execute(request::<(), _>(
                Method::POST,
                format!("{REQUESTS}/{id}/inspect"),
                None,
                None,
            ))
            .await
    }
    /// Start matching.
    /// # Errors
    /// Returns an error when the service request fails.
    pub async fn start(&self, id: MatchingRequestId) -> Result<MatchingRequestResponse> {
        self.core
            .execute(request::<(), _>(
                Method::POST,
                format!("{REQUESTS}/{id}/start"),
                None,
                None,
            ))
            .await
    }
    /// List results for a matching request.
    /// # Errors
    /// Returns an error when the service request fails.
    pub async fn list_results(
        &self,
        id: MatchingRequestId,
        page: u32,
        limit: u32,
        order: Option<&str>,
    ) -> Result<MatchingResultPage> {
        let mut q = pagination(page, limit, order);
        q.push(("matchingRequestId_equals".into(), id.to_string()));
        self.core
            .execute(request::<(), _>(Method::GET, RESULTS, Some(q), None))
            .await
    }
    /// Get a matching result.
    /// # Errors
    /// Returns an error when the service request fails.
    pub async fn get_result(&self, id: MatchingResultId) -> Result<MatchingResultResponse> {
        self.core
            .execute(request::<(), _>(
                Method::GET,
                format!("{RESULTS}/{id}"),
                None,
                None,
            ))
            .await
    }
    /// Update selected matching results.
    /// # Errors
    /// Returns an error when the service request fails.
    pub async fn update_results(
        &self,
        input: &MatchingResultsUpdate,
    ) -> Result<Vec<MatchingResultResponse>> {
        self.core
            .execute(request(Method::PATCH, RESULTS, None, Some(input)))
            .await
    }
    /// Set the status of selected matching results.
    /// # Errors
    /// Returns an error when the service request fails.
    pub async fn set_result_status(
        &self,
        input: &MatchingResultsStatusUpdate,
    ) -> Result<MatchingResultsUpdateResponse> {
        self.core
            .execute(request(
                Method::PUT,
                format!("{RESULTS}/status"),
                None,
                Some(input),
            ))
            .await
    }
    /// Preview an uploaded document.
    /// # Errors
    /// Returns an error when the service request fails.
    pub async fn preview(
        &self,
        id: DocumentId,
        sheet: Option<&str>,
        range: Option<&str>,
    ) -> Result<DocumentPreviewResponse> {
        let mut q = Vec::new();
        if let Some(v) = sheet {
            q.push(("sheetName".into(), v.into()));
        }
        if let Some(v) = range {
            q.push(("range".into(), v.into()));
        }
        self.core
            .execute(request::<(), _>(
                Method::GET,
                format!("/api/bulk-matching/v1/documents/{id}/preview"),
                Some(q),
                None,
            ))
            .await
    }
}
impl Client<CompanyScoped> {
    /// Access bulk-matching workflows.
    #[must_use]
    pub fn bulk_matching(&self) -> BulkMatching<'_> {
        BulkMatching { core: self.core() }
    }
}
#[cfg(test)]
mod tests;
