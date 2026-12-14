//! Report files, templates, themes and disclosures.
use super::{ReportStatus, ReportType};
use crate::{
    Client, CompanyScoped, Result,
    client::ClientCore,
    ids::{
        CompanyId, DisclosureId, DisclosureResponseId, ReportFileId, ReportId, ReportTemplateId,
        ReportThemeId,
    },
    protocol::RequestSpec,
};
use reqwest::Method;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// The format of a generated report file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ReportFileType {
    Pdf,
    Xlsx,
    Docx,
    Json,
}
/// A generated report file.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct ReportFile {
    /// File ID.
    #[schemars(with = "String")]
    pub id: ReportFileId,
    /// Parent report ID.
    #[schemars(with = "String")]
    pub report_id: ReportId,
    /// Generation state.
    pub report_status: ReportStatus,
    /// Report type.
    pub report_type: ReportType,
    /// File type.
    pub file_type: ReportFileType,
}
/// A report template.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct ReportTemplate {
    /// Template ID.
    #[schemars(with = "String")]
    pub id: ReportTemplateId,
    /// Display name.
    pub name: Option<String>,
    /// Report type.
    pub report_type: ReportType,
    /// Output file type.
    pub report_file_type: ReportFileType,
    /// Owning company, if company-specific.
    #[schemars(with = "Option<String>")]
    pub company_id: Option<CompanyId>,
}
/// A presigned report download descriptor. The URL is a bearer credential.
#[derive(Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct ReportDownload {
    /// Object ID.
    #[schemars(with = "String")]
    pub id: Uuid,
    /// Temporary presigned URL.
    pub url: String,
}
impl std::fmt::Debug for ReportDownload {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ReportDownload")
            .field("id", &self.id)
            .field("url", &"<redacted presigned URL>")
            .finish()
    }
}
/// Stable disclosure identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum DisclosureSlug {
    VerifierContactInfo,
    AuditingContactInfo,
    ReportingContext,
    ConsolidationMethodApproach,
    MethodologyAdditionalContext,
    OrgBoundariesAdditionalContext,
    ReportingBoundariesAdditionalContext,
    ApproachToBaseYearReporting,
    ReviewAndAuditingContext,
    ReportingTeamAndResponsibilities,
    DataCollectionProcess,
    StakeholderEngagement,
    ImprovementPlan,
}
/// A disclosure question.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct Disclosure {
    /// Disclosure ID.
    #[schemars(with = "String")]
    pub id: DisclosureId,
    /// Stable slug.
    pub slug: DisclosureSlug,
    /// Question text.
    pub question: String,
    /// Help text.
    pub tooltip: String,
    /// Default response text.
    pub default_response: String,
    /// Display position.
    pub position: f64,
}
/// A response to a disclosure.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct DisclosureResponse {
    /// Response ID.
    #[schemars(with = "String")]
    pub id: DisclosureResponseId,
    /// Response text, if set.
    pub response: Option<String>,
    /// Disclosure ID.
    #[schemars(with = "String")]
    pub disclosure_id: DisclosureId,
    /// Whether this is the default response.
    pub is_default_response: bool,
}
/// Editable disclosure response text.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DisclosureResponseInput {
    /// Response text, or null.
    pub response: Option<String>,
}
/// Report theme image metadata.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct ThemeImage {
    /// Image ID.
    #[schemars(with = "String")]
    pub id: Uuid,
    /// Image URL, if available.
    pub url: Option<String>,
}
/// Editable report theme properties.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ReportThemeInput {
    /// Background color.
    pub background_color: String,
    /// Include front cover.
    pub has_front_cover: bool,
    /// Include back cover.
    pub has_back_cover: bool,
    /// Theme title.
    pub title: String,
    /// Theme image, if present.
    pub image: Option<ThemeImage>,
}
/// Report theme.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct ReportTheme {
    /// Theme ID.
    #[schemars(with = "String")]
    pub id: ReportThemeId,
    /// Background color.
    pub background_color: String,
    /// Include front cover.
    pub has_front_cover: bool,
    /// Include back cover.
    pub has_back_cover: bool,
    /// Theme title.
    pub title: String,
    /// Theme image, if present.
    pub image: Option<ThemeImage>,
}
#[derive(Serialize)]
struct ResponseWire<'a> {
    id: DisclosureResponseId,
    #[serde(flatten)]
    input: &'a DisclosureResponseInput,
}
/// Company-scoped report catalogue operations.
#[derive(Clone, Copy)]
pub struct ReportCatalog<'a> {
    core: &'a ClientCore,
}
impl ReportCatalog<'_> {
    /// List files for a report.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn files(&self, id: ReportId) -> Result<Vec<ReportFile>> {
        self.core
            .execute(RequestSpec::<(), Vec<ReportFile>>::new(
                Method::GET,
                "/api/reports/v1/report-files",
                Some(vec![("reportId".into(), id.to_string())]),
                None,
            ))
            .await
    }
    /// Request a presigned URL for a report file.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn file_url(&self, id: ReportFileId) -> Result<ReportDownload> {
        self.core
            .execute(RequestSpec::<(), ReportDownload>::new(
                Method::GET,
                format!("/api/reports/v1/report-files/{id}/presigned-url"),
                None,
                None,
            ))
            .await
    }
    /// Request a presigned URL for a report output.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn report_url(
        &self,
        id: ReportId,
        report_type: ReportType,
        file_type: ReportFileType,
    ) -> Result<ReportDownload> {
        let report_type =
            serde_json::to_value(report_type).map_err(|e| crate::Error::InvalidInput {
                message: e.to_string(),
            })?;
        let file_type =
            serde_json::to_value(file_type).map_err(|e| crate::Error::InvalidInput {
                message: e.to_string(),
            })?;
        self.core
            .execute(RequestSpec::<(), ReportDownload>::new(
                Method::GET,
                format!("/api/reports/v1/reports/{id}/presigned-url"),
                Some(vec![
                    (
                        "reportType".into(),
                        report_type.as_str().unwrap_or_default().into(),
                    ),
                    (
                        "fileType".into(),
                        file_type.as_str().unwrap_or_default().into(),
                    ),
                ]),
                None,
            ))
            .await
    }
    /// List report templates.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn templates(&self) -> Result<Vec<ReportTemplate>> {
        self.core
            .execute(RequestSpec::<(), Vec<ReportTemplate>>::new(
                Method::GET,
                "/api/reports/v1/report-templates",
                None,
                None,
            ))
            .await
    }
    /// List disclosures.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn disclosures(&self) -> Result<Vec<Disclosure>> {
        self.core
            .execute(RequestSpec::<(), Vec<Disclosure>>::new(
                Method::GET,
                "/api/reports/v1/disclosures",
                None,
                None,
            ))
            .await
    }
    /// List disclosure responses.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn responses(&self) -> Result<Vec<DisclosureResponse>> {
        self.core
            .execute(RequestSpec::<(), Vec<DisclosureResponse>>::new(
                Method::GET,
                "/api/reports/v1/disclosure-responses",
                None,
                None,
            ))
            .await
    }
    /// Get a disclosure response.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn response(&self, id: DisclosureResponseId) -> Result<DisclosureResponse> {
        self.core
            .execute(RequestSpec::<(), DisclosureResponse>::new(
                Method::GET,
                format!("/api/reports/v1/disclosure-responses/{id}"),
                None,
                None,
            ))
            .await
    }
    /// Update a disclosure response.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn update_response(
        &self,
        id: DisclosureResponseId,
        input: &DisclosureResponseInput,
    ) -> Result<DisclosureResponse> {
        self.core
            .execute(RequestSpec::new(
                Method::PUT,
                format!("/api/reports/v1/disclosure-responses/{id}"),
                None,
                Some(ResponseWire { id, input }),
            ))
            .await
    }
    /// List report themes.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn themes(&self) -> Result<Vec<ReportTheme>> {
        self.core
            .execute(RequestSpec::<(), Vec<ReportTheme>>::new(
                Method::GET,
                "/api/reports/v1/themes",
                None,
                None,
            ))
            .await
    }
    /// Update a report theme.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn update_theme(
        &self,
        id: ReportThemeId,
        input: &ReportThemeInput,
    ) -> Result<ReportTheme> {
        self.core
            .execute(RequestSpec::new(
                Method::PUT,
                format!("/api/reports/v1/themes/{id}"),
                None,
                Some(input),
            ))
            .await
    }
}
impl Client<CompanyScoped> {
    /// Access report catalogue operations.
    #[must_use]
    pub fn report_catalog(&self) -> ReportCatalog<'_> {
        ReportCatalog { core: self.core() }
    }
}
