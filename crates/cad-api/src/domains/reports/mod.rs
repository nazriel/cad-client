//! Generated-report creation and progress inspection.
mod catalog;
mod inventory_export;
pub use catalog::{
    Disclosure, DisclosureResponse, DisclosureResponseInput, DisclosureSlug, ReportCatalog,
    ReportDownload, ReportFile, ReportFileType, ReportTemplate, ReportTheme, ReportThemeInput,
    ThemeImage,
};
pub use inventory_export::{
    InventoryExportInput, InventoryExportPage, InventoryExportRow, InventoryExports,
};

use jiff::Timestamp;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{
    Client, CompanyScoped, Result,
    client::ClientCore,
    domains::DeleteResult,
    ids::{OrganizationalUnitId, ReportId, ReportingPeriodId},
};

const REPORTS_PATH: &str = "/api/reports/v1/reports";

/// Report formats supported by the current CAD backend.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[non_exhaustive]
pub enum ReportType {
    /// Native Carbon+Alt+Delete report.
    #[serde(rename = "CARBON_ALT_DELETE")]
    CarbonAltDelete,
    /// ISO 14064 report.
    #[serde(rename = "ISO14064")]
    Iso14064,
    /// GHG Protocol report.
    #[serde(rename = "GHG_PROTOCOL")]
    GhgProtocol,
    /// Excel inventory dump.
    #[serde(rename = "DATA_DUMP")]
    DataDump,
    /// Machine-readable report data.
    #[serde(rename = "REPORT_DATA")]
    ReportData,
    /// European Sustainability Reporting Standards report.
    #[serde(rename = "ESRS")]
    Esrs,
    /// UK Streamlined Energy and Carbon Reporting report.
    #[serde(rename = "SECR")]
    Secr,
    /// Spanish MITECO report.
    #[serde(rename = "MITECO")]
    Miteco,
    /// French BEGES report.
    #[serde(rename = "BEGES")]
    Beges,
    /// CO2 Performance Ladder report.
    #[serde(rename = "CO2_PERFORMANCE_LADDER")]
    Co2PerformanceLadder,
    /// Product carbon-footprint report.
    #[serde(rename = "PCF")]
    Pcf,
    /// Company-specific report.
    #[serde(rename = "CUSTOM")]
    Custom,
    /// Snapshot generation record.
    #[serde(rename = "SNAPSHOT")]
    Snapshot,
}

/// Lifecycle state used for both report data and generated files.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ReportStatus {
    /// Work is still running.
    Processing,
    /// Work completed successfully.
    Done,
    /// Work failed.
    Failed,
}

/// Language supported by report generation.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[non_exhaustive]
pub enum ReportLanguage {
    /// Czech.
    #[serde(rename = "CS")]
    Cs,
    /// Danish.
    #[serde(rename = "DA")]
    Da,
    /// German.
    #[serde(rename = "DE")]
    De,
    /// English.
    #[serde(rename = "EN")]
    En,
    /// British English.
    #[default]
    #[serde(rename = "EN_GB")]
    EnGb,
    /// American English.
    #[serde(rename = "EN_US")]
    EnUs,
    /// Spanish.
    #[serde(rename = "ES")]
    Es,
    /// Finnish.
    #[serde(rename = "FI")]
    Fi,
    /// French.
    #[serde(rename = "FR")]
    Fr,
    /// Italian.
    #[serde(rename = "IT")]
    It,
    /// Dutch.
    #[serde(rename = "NL")]
    Nl,
    /// Portuguese.
    #[serde(rename = "PT")]
    Pt,
    /// Swedish.
    #[serde(rename = "SV")]
    Sv,
}

/// Input for creating an asynchronous report-generation job.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ReportCreate {
    /// Display name of the generated report.
    pub name: String,
    /// Organizational unit used as report scope.
    #[schemars(with = "String")]
    pub organizational_unit_id: OrganizationalUnitId,
    /// Current reporting period.
    #[schemars(with = "String")]
    pub reporting_period_id: ReportingPeriodId,
    /// Baseline reporting period.
    #[schemars(with = "String")]
    pub base_reporting_period_id: ReportingPeriodId,
    /// Requested report format.
    pub report_type: ReportType,
    /// Output language. Missing JSON values default to English.
    #[serde(default)]
    pub language: ReportLanguage,
}

impl ReportCreate {
    /// Creates report input with the backend-compatible English default.
    #[must_use]
    pub fn new(
        name: impl Into<String>,
        organizational_unit_id: OrganizationalUnitId,
        reporting_period_id: ReportingPeriodId,
        base_reporting_period_id: ReportingPeriodId,
        report_type: ReportType,
    ) -> Self {
        Self {
            name: name.into(),
            organizational_unit_id,
            reporting_period_id,
            base_reporting_period_id,
            report_type,
            language: ReportLanguage::default(),
        }
    }
}

/// A report-generation record returned immediately after creation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct Report {
    /// Stable report identifier.
    #[schemars(with = "String")]
    pub id: ReportId,
    /// Display name, if retained by the backend.
    pub name: Option<String>,
    /// Organizational unit scope.
    #[schemars(with = "Option<String>")]
    pub organizational_unit_id: Option<OrganizationalUnitId>,
    /// Current reporting period.
    #[schemars(with = "Option<String>")]
    pub reporting_period_id: Option<ReportingPeriodId>,
    /// Baseline reporting period.
    #[schemars(with = "Option<String>")]
    pub base_reporting_period_id: Option<ReportingPeriodId>,
    /// JSON version.
    pub json_version: i64,
    /// Creation timestamp.
    #[schemars(schema_with = "crate::temporal_schema::timestamp")]
    pub created_on: Timestamp,
    /// Creator's first name.
    pub creator_first_name: Option<String>,
    /// Creator's last name.
    pub creator_last_name: Option<String>,
    /// Generation state of the underlying report data.
    pub report_status: ReportStatus,
    /// Associated snapshot, if this record was generated for a snapshot.
    #[schemars(with = "Option<String>")]
    pub snapshot_id: Option<Uuid>,
    /// Output language.
    pub language: ReportLanguage,
}

/// Report record enriched with generated-file progress.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct ReportWithProgress {
    /// Shared report metadata and data-generation state.
    #[serde(flatten)]
    pub report: Report,
    /// Aggregate generated-file state.
    pub report_file_status: ReportStatus,
    /// Successfully generated files.
    pub done_report_files: u64,
    /// Failed generated files.
    pub failed_report_files: u64,
    /// Expected generated files.
    pub count_report_files: u64,
}

/// Fields accepted when updating a report.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ReportUpdate {
    /// Report name, if set.
    pub name: Option<String>,
    /// Organizational scope, if set.
    #[schemars(with = "Option<String>")]
    pub organizational_unit_id: Option<OrganizationalUnitId>,
    /// Reporting period, if set.
    #[schemars(with = "Option<String>")]
    pub reporting_period_id: Option<ReportingPeriodId>,
    /// Baseline period, if set.
    #[schemars(with = "Option<String>")]
    pub base_reporting_period_id: Option<ReportingPeriodId>,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ReportUpdateWire<'a> {
    id: ReportId,
    #[serde(flatten)]
    input: &'a ReportUpdate,
}

impl ReportWithProgress {
    /// Whether all expected files completed without failures.
    #[must_use]
    pub const fn is_complete(&self) -> bool {
        matches!(self.report.report_status, ReportStatus::Done)
            && self.count_report_files > 0
            && self.failed_report_files == 0
            && self.done_report_files == self.count_report_files
    }

    /// Whether data generation or at least one file failed.
    #[must_use]
    pub const fn has_failed(&self) -> bool {
        matches!(self.report.report_status, ReportStatus::Failed)
            || matches!(self.report_file_status, ReportStatus::Failed)
            || self.failed_report_files > 0
    }
}

mod requests {
    use super::{
        DeleteResult, REPORTS_PATH, Report, ReportCreate, ReportId, ReportUpdate, ReportUpdateWire,
        ReportWithProgress,
    };
    use crate::protocol::RequestSpec;
    use reqwest::Method;

    pub(super) fn list() -> RequestSpec<(), Vec<ReportWithProgress>> {
        RequestSpec::new(Method::GET, REPORTS_PATH, None, None)
    }

    pub(super) fn get(id: ReportId) -> RequestSpec<(), ReportWithProgress> {
        RequestSpec::new(Method::GET, format!("{REPORTS_PATH}/{id}"), None, None)
    }

    pub(super) fn create(input: &ReportCreate) -> RequestSpec<&ReportCreate, Report> {
        RequestSpec::new(Method::POST, REPORTS_PATH, None, Some(input))
    }
    pub(super) fn update(
        id: ReportId,
        input: &ReportUpdate,
    ) -> RequestSpec<ReportUpdateWire<'_>, Report> {
        RequestSpec::new(
            Method::PUT,
            format!("{REPORTS_PATH}/{id}"),
            None,
            Some(ReportUpdateWire { id, input }),
        )
    }
    pub(super) fn delete(id: ReportId) -> RequestSpec<(), DeleteResult<ReportId>> {
        RequestSpec::new(Method::DELETE, format!("{REPORTS_PATH}/{id}"), None, None)
    }
}

/// Report operations.
#[derive(Clone, Copy)]
pub struct Reports<'client> {
    core: &'client ClientCore,
}

impl<'client> Reports<'client> {
    pub(crate) const fn new(core: &'client ClientCore) -> Self {
        Self { core }
    }

    /// Lists report records with aggregate file progress.
    ///
    /// # Errors
    ///
    /// Returns [`crate::Error`] for transport, protocol, authentication, or API failures.
    pub async fn list(&self) -> Result<Vec<ReportWithProgress>> {
        self.core.execute(requests::list()).await
    }

    /// Gets one report with file progress.
    ///
    /// # Errors
    ///
    /// Returns [`crate::Error`] for transport, protocol, authentication, or API failures.
    pub async fn get(&self, id: ReportId) -> Result<ReportWithProgress> {
        self.core.execute(requests::get(id)).await
    }

    /// Starts asynchronous report generation.
    ///
    /// # Errors
    ///
    /// Returns [`crate::Error`] for transport, protocol, authentication, or API failures.
    pub async fn create(&self, input: &ReportCreate) -> Result<Report> {
        self.core.execute(requests::create(input)).await
    }
    /// Update a report using an ID-free input.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn update(&self, id: ReportId, input: &ReportUpdate) -> Result<Report> {
        self.core.execute(requests::update(id, input)).await
    }
    /// Delete a report.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn delete(&self, id: ReportId) -> Result<DeleteResult<ReportId>> {
        self.core.execute(requests::delete(id)).await
    }
}

impl Client<CompanyScoped> {
    /// Accesses generated-report operations.
    #[must_use]
    pub fn reports(&self) -> Reports<'_> {
        Reports::new(self.core())
    }
}

#[cfg(test)]
mod tests;
