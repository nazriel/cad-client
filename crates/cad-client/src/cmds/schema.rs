//! Offline schemas for the CLI contract.
//!
//! These documents describe the arguments and values a caller supplies to this
//! binary, rather than exposing API-only implementation details such as a
//! server-managed identifier.

use clap::{Args, Subcommand};
use serde_json::{Value, json};

use crate::cli::help::{self, Example};
use crate::error::CliError;
use crate::support::terminal::Terminal;

const SCHEMA_VERSION: u64 = 1;

/// Inspect machine-readable schemas for CLI resources and operations.
#[derive(Debug, Args)]
#[command(arg_required_else_help = true)]
pub struct Group {
    #[command(subcommand)]
    command: Command,
}

const LIST_EXAMPLES: &[Example] = &[Example::new(
    "cad-cli schema list",
    "List the resources that have a CLI schema",
)];

const BENCHMARK_EXAMPLES: &[Example] = &[Example::new(
    "cad-cli schema benchmark > benchmark-cli-schema.json",
    "Save the benchmark command contract for an automation or LLM client",
)];
const BUSINESS_METRIC_EXAMPLES: &[Example] = &[Example::new(
    "cad-cli schema business-metric",
    "Print the business-metric command contract",
)];
const BUSINESS_METRIC_VALUE_EXAMPLES: &[Example] = &[Example::new(
    "cad-cli schema business-metric-value",
    "Print the business-metric-value command contract",
)];

const ACTIVITY_CATEGORY_EXAMPLES: &[Example] = &[Example::new(
    "cad-cli schema activity-category",
    "Print the activity-category command contract",
)];

const ACTIVITY_GROUP_EXAMPLES: &[Example] = &[Example::new(
    "cad-cli schema activity-group",
    "Print the activity-group command contract",
)];

const USER_EXAMPLES: &[Example] = &[Example::new(
    "cad-cli schema user",
    "Print the user command contract",
)];

const COMPANY_EXAMPLES: &[Example] = &[Example::new(
    "cad-cli schema company",
    "Print the company command contract",
)];

const COMPANY_TEMPLATE_EXAMPLES: &[Example] = &[Example::new(
    "cad-cli schema company-template",
    "Print the company-template command contract",
)];
const CUSTOM_FIELD_EXAMPLES: &[Example] = &[Example::new(
    "cad-cli schema custom-field",
    "Print the custom-field command contract",
)];
const CUSTOM_OPTION_EXAMPLES: &[Example] = &[Example::new(
    "cad-cli schema custom-option",
    "Print the custom-option command contract",
)];

const REQUEST_ITEM_EXAMPLES: &[Example] = &[Example::new(
    "cad-cli schema request-item",
    "Print the request-item command contract",
)];
const REPORTING_PERIOD_EXAMPLES: &[Example] = &[Example::new(
    "cad-cli schema reporting-period",
    "Print the reporting-period command contract",
)];
const REPORT_EXAMPLES: &[Example] = &[Example::new(
    "cad-cli schema report",
    "Print the report command contract",
)];
const DISCLOSURE_EXAMPLES: &[Example] = &[Example::new(
    "cad-cli schema disclosure",
    "Print the disclosure command contract",
)];
const DISCLOSURE_RESPONSE_EXAMPLES: &[Example] = &[Example::new(
    "cad-cli schema disclosure-response",
    "Print the disclosure-response command contract",
)];
const REPORT_FILE_EXAMPLES: &[Example] = &[Example::new(
    "cad-cli schema report-file",
    "Print the report-file command contract",
)];
const REPORT_TEMPLATE_EXAMPLES: &[Example] = &[Example::new(
    "cad-cli schema report-template",
    "Print the report-template command contract",
)];
const REPORT_THEME_EXAMPLES: &[Example] = &[Example::new(
    "cad-cli schema report-theme",
    "Print the report-theme command contract",
)];
const INVENTORY_EXPORT_EXAMPLES: &[Example] = &[Example::new(
    "cad-cli schema inventory-export",
    "Print the inventory-export command contract",
)];
const IMPORT_EXAMPLES: &[Example] = &[Example::new(
    "cad-cli schema import",
    "Print the import command contract",
)];
const IMPORT_COLUMN_EXAMPLES: &[Example] = &[Example::new(
    "cad-cli schema import-column-mapping",
    "Print the import column-mapping contract",
)];
const IMPORT_AI_EXAMPLES: &[Example] = &[Example::new(
    "cad-cli schema import-ai",
    "Print the import AI extraction contract",
)];
const IMPORT_PREVIEW_EXAMPLES: &[Example] = &[Example::new(
    "cad-cli schema import-preview",
    "Print the import preview contract",
)];
const IMPORT_SHEET_EXAMPLES: &[Example] = &[Example::new(
    "cad-cli schema import-sheet-mapping",
    "Print the import sheet-mapping contract",
)];
const IMPORT_VALUE_EXAMPLES: &[Example] = &[Example::new(
    "cad-cli schema import-value-mapping",
    "Print the import value-mapping contract",
)];

const ORGANIZATIONAL_UNIT_EXAMPLES: &[Example] = &[Example::new(
    "cad-cli schema organizational-unit",
    "Print the organizational-unit command contract",
)];

const STATUS_EXAMPLES: &[Example] = &[Example::new(
    "cad-cli schema status",
    "Print the status command contract",
)];
const SIMULATION_EXAMPLES: &[Example] = &[Example::new(
    "cad-cli schema simulation",
    "Print the simulation command contract",
)];
const SIM_ACTION_EXAMPLES: &[Example] = &[Example::new(
    "cad-cli schema simulation-action",
    "Print the simulation-action command contract",
)];
const SIM_GROUP_EXAMPLES: &[Example] = &[Example::new(
    "cad-cli schema simulation-group",
    "Print the simulation-group command contract",
)];
const SIM_MANIPULATION_EXAMPLES: &[Example] = &[Example::new(
    "cad-cli schema simulation-manipulation",
    "Print the simulation-manipulation command contract",
)];
const STATUS_GROUP_EXAMPLES: &[Example] = &[Example::new(
    "cad-cli schema status-group",
    "Print the status-group command contract",
)];
const STATUS_SET_EXAMPLES: &[Example] = &[Example::new(
    "cad-cli schema status-set",
    "Print the status-set command contract",
)];

const TARGET_EXAMPLES: &[Example] = &[Example::new(
    "cad-cli schema target",
    "Print the target command contract",
)];
const TARGET_SET_EXAMPLES: &[Example] = &[Example::new(
    "cad-cli schema target-set",
    "Print the target-set command contract",
)];
const UNIT_EXAMPLES: &[Example] = &[Example::new(
    "cad-cli schema unit",
    "Print the unit command contract",
)];
const PRODUCT_EXAMPLES: &[Example] = &[Example::new(
    "cad-cli schema product",
    "Print the product schema",
)];
const ALLOCATIONKEY_EXAMPLES: &[Example] = &[Example::new(
    "cad-cli schema allocation-key",
    "Print the allocation-key schema",
)];
const PRODUCTALLOCATION_EXAMPLES: &[Example] = &[Example::new(
    "cad-cli schema product-allocation",
    "Print the product-allocation schema",
)];
const RISKUNIT_EXAMPLES: &[Example] = &[Example::new(
    "cad-cli schema risk-unit",
    "Print the risk-unit schema",
)];
const RISKRESULT_EXAMPLES: &[Example] = &[Example::new(
    "cad-cli schema risk-result",
    "Print the risk-result schema",
)];
const SYSTEMTHEME_EXAMPLES: &[Example] = &[Example::new(
    "cad-cli schema system-theme",
    "Print the system-theme schema",
)];
const THEME_EXAMPLES: &[Example] = &[Example::new(
    "cad-cli schema theme",
    "Print the theme schema",
)];
const COMMENT_EXAMPLES: &[Example] = &[Example::new(
    "cad-cli schema comment",
    "Print the comment schema",
)];
const DOCUMENT_EXAMPLES: &[Example] = &[Example::new(
    "cad-cli schema document",
    "Print the document schema",
)];
const FORMULA_EXAMPLES: &[Example] = &[Example::new(
    "cad-cli schema formula",
    "Print the formula schema",
)];
const INVENTORY_LINE_EXAMPLES: &[Example] = &[Example::new(
    "cad-cli schema inventory-line",
    "Print the inventory-line schema",
)];
const MATCHING_REQUEST_EXAMPLES: &[Example] = &[Example::new(
    "cad-cli schema matching-request",
    "Print the matching request contract",
)];
const MATCHING_RESULT_EXAMPLES: &[Example] = &[Example::new(
    "cad-cli schema matching-result",
    "Print the matching result contract",
)];
const MATCHING_DOCUMENT_EXAMPLES: &[Example] = &[Example::new(
    "cad-cli schema matching-document",
    "Print the matching document contract",
)];
const PUBLISHER_EXAMPLES: &[Example] = &[Example::new(
    "cad-cli schema publisher",
    "Print the publisher contract",
)];
const PUBLICATION_EXAMPLES: &[Example] = &[Example::new(
    "cad-cli schema publication",
    "Print the publication contract",
)];
const DATASET_EXAMPLES: &[Example] = &[Example::new(
    "cad-cli schema dataset",
    "Print the dataset contract",
)];
const DATASET_VERSION_EXAMPLES: &[Example] = &[Example::new(
    "cad-cli schema dataset-version",
    "Print the dataset version contract",
)];
const EMISSION_UNIT_EXAMPLES: &[Example] = &[Example::new(
    "cad-cli schema emission-unit",
    "Print the emission unit contract",
)];
const EMISSION_FACTOR_EXAMPLES: &[Example] = &[Example::new(
    "cad-cli schema emission-factor",
    "Print the factor contract",
)];
const EMISSION_KEYWORD_EXAMPLES: &[Example] = &[Example::new(
    "cad-cli schema emission-keyword",
    "Print the keyword contract",
)];
const EMISSION_ATTRIBUTE_EXAMPLES: &[Example] = &[Example::new(
    "cad-cli schema emission-attribute",
    "Print the attribute contract",
)];
const LOCATION_EXAMPLES: &[Example] = &[Example::new(
    "cad-cli schema location",
    "Print the location lookup contract",
)];
const UNIT_CLASS_EXAMPLES: &[Example] = &[Example::new(
    "cad-cli schema unit-class",
    "Print the unit-class command contract",
)];
const UNCERTAINTY_EXAMPLES: &[Example] = &[Example::new(
    "cad-cli schema uncertainty",
    "Print the uncertainty command contract",
)];

#[derive(Debug, Subcommand)]
enum Command {
    /// List resources with schemas available from this CLI.
    #[command(after_help = help::examples(LIST_EXAMPLES))]
    List,
    /// Print the CLI schema for company activity categories.
    #[command(after_help = help::examples(ACTIVITY_CATEGORY_EXAMPLES))]
    ActivityCategory,
    /// Print the CLI schema for company activity groups.
    #[command(after_help = help::examples(ACTIVITY_GROUP_EXAMPLES))]
    ActivityGroup,
    /// Print the CLI schema for session-level companies.
    #[command(after_help = help::examples(COMPANY_EXAMPLES))]
    Company,
    /// Print the CLI schema for reusable session-level company templates.
    #[command(after_help = help::examples(COMPANY_TEMPLATE_EXAMPLES))]
    CompanyTemplate,
    /// Print the CLI schema for users.
    #[command(after_help = help::examples(USER_EXAMPLES))]
    User,
    /// Print the CLI schema for custom fields.
    #[command(after_help = help::examples(CUSTOM_FIELD_EXAMPLES))]
    CustomField,
    /// Print the CLI schema for custom options.
    #[command(after_help = help::examples(CUSTOM_OPTION_EXAMPLES))]
    CustomOption,
    /// Print the CLI schema for data request items.
    #[command(after_help = help::examples(REQUEST_ITEM_EXAMPLES))]
    RequestItem,
    /// Print the CLI schema for the singleton company benchmark.
    #[command(after_help = help::examples(BENCHMARK_EXAMPLES))]
    Benchmark,
    /// Print the CLI schema for business metrics.
    #[command(after_help=help::examples(BUSINESS_METRIC_EXAMPLES))]
    BusinessMetric,
    /// Print the CLI schema for business metric values.
    #[command(after_help=help::examples(BUSINESS_METRIC_VALUE_EXAMPLES))]
    BusinessMetricValue,
    /// Print the CLI schema for company reporting periods.
    #[command(after_help = help::examples(REPORTING_PERIOD_EXAMPLES))]
    ReportingPeriod,
    /// Print the CLI schema for reports.
    #[command(after_help = help::examples(REPORT_EXAMPLES))]
    Report,
    /// Print the CLI schema for disclosures.
    #[command(after_help=help::examples(DISCLOSURE_EXAMPLES))]
    Disclosure,
    /// Print the CLI schema for disclosure responses.
    #[command(after_help=help::examples(DISCLOSURE_RESPONSE_EXAMPLES))]
    DisclosureResponse,
    /// Print the CLI schema for report files.
    #[command(after_help=help::examples(REPORT_FILE_EXAMPLES))]
    ReportFile,
    /// Print the CLI schema for report templates.
    #[command(after_help=help::examples(REPORT_TEMPLATE_EXAMPLES))]
    ReportTemplate,
    /// Print the CLI schema for report themes.
    #[command(after_help=help::examples(REPORT_THEME_EXAMPLES))]
    ReportTheme,
    /// Print the CLI schema for inventory exports.
    #[command(after_help=help::examples(INVENTORY_EXPORT_EXAMPLES))]
    InventoryExport,
    /// Print the CLI schema for imports.
    #[command(after_help=help::examples(IMPORT_EXAMPLES))]
    Import,
    /// Print the CLI schema for import column mappings.
    #[command(after_help=help::examples(IMPORT_COLUMN_EXAMPLES))]
    ImportColumnMapping,
    /// Print the CLI schema for import AI extraction.
    #[command(after_help=help::examples(IMPORT_AI_EXAMPLES))]
    ImportAi,
    /// Print the CLI schema for import previews.
    #[command(after_help=help::examples(IMPORT_PREVIEW_EXAMPLES))]
    ImportPreview,
    /// Print the CLI schema for import sheet mappings.
    #[command(after_help=help::examples(IMPORT_SHEET_EXAMPLES))]
    ImportSheetMapping,
    /// Print the CLI schema for import value mappings.
    #[command(after_help=help::examples(IMPORT_VALUE_EXAMPLES))]
    ImportValueMapping,
    /// Print the CLI schema for company targets.
    #[command(after_help = help::examples(TARGET_EXAMPLES))]
    Target,
    /// Print the CLI schema for the company target set.
    #[command(after_help = help::examples(TARGET_SET_EXAMPLES))]
    TargetSet,
    /// Print the CLI schema for units.
    #[command(after_help = help::examples(UNIT_EXAMPLES))]
    Unit,
    /// Print the CLI schema for product.
    #[command(after_help = help::examples(PRODUCT_EXAMPLES))]
    Product,
    /// Print the CLI schema for allocation-key.
    #[command(after_help = help::examples(ALLOCATIONKEY_EXAMPLES))]
    AllocationKey,
    /// Print the CLI schema for product-allocation.
    #[command(after_help = help::examples(PRODUCTALLOCATION_EXAMPLES))]
    ProductAllocation,
    /// Print the CLI schema for risk-unit.
    #[command(after_help = help::examples(RISKUNIT_EXAMPLES))]
    RiskUnit,
    /// Print the CLI schema for risk-result.
    #[command(after_help = help::examples(RISKRESULT_EXAMPLES))]
    RiskResult,
    /// Print the CLI schema for system-theme.
    #[command(after_help = help::examples(SYSTEMTHEME_EXAMPLES))]
    SystemTheme,
    /// Print the CLI schema for theme.
    #[command(after_help = help::examples(THEME_EXAMPLES))]
    Theme,
    /// Print the CLI schema for comments.
    #[command(after_help = help::examples(COMMENT_EXAMPLES))]
    Comment,
    /// Print the CLI schema for documents.
    #[command(after_help = help::examples(DOCUMENT_EXAMPLES))]
    Document,
    /// Print the CLI schema for formulas.
    #[command(after_help = help::examples(FORMULA_EXAMPLES))]
    Formula,
    /// Print the CLI schema for inventory lines.
    #[command(after_help = help::examples(INVENTORY_LINE_EXAMPLES))]
    InventoryLine,
    /// Print the CLI schema for location lookup.
    #[command(after_help = help::examples(LOCATION_EXAMPLES))]
    Location,
    /// Print the emission keyword schema.
    #[command(after_help = help::examples(EMISSION_KEYWORD_EXAMPLES))]
    EmissionKeyword,
    /// Print the emission factor schema.
    #[command(after_help = help::examples(EMISSION_FACTOR_EXAMPLES))]
    EmissionFactor,
    /// Print the dataset schema.
    #[command(after_help=help::examples(DATASET_EXAMPLES))]
    Dataset,
    /// Print the dataset version schema.
    #[command(after_help=help::examples(DATASET_VERSION_EXAMPLES))]
    DatasetVersion,
    /// Print the publisher schema.
    #[command(after_help = help::examples(PUBLISHER_EXAMPLES))]
    Publisher,
    /// Print the publication schema.
    #[command(after_help = help::examples(PUBLICATION_EXAMPLES))]
    Publication,
    /// Print the emission unit schema.
    #[command(after_help=help::examples(EMISSION_UNIT_EXAMPLES))]
    EmissionUnit,
    /// Print matching request schema.
    #[command(after_help=help::examples(MATCHING_REQUEST_EXAMPLES))]
    MatchingRequest,
    /// Print matching result schema.
    #[command(after_help=help::examples(MATCHING_RESULT_EXAMPLES))]
    MatchingResult,
    /// Print matching document schema.
    #[command(after_help=help::examples(MATCHING_DOCUMENT_EXAMPLES))]
    MatchingDocument,
    /// Print the emission attribute schema.
    #[command(after_help = help::examples(EMISSION_ATTRIBUTE_EXAMPLES))]
    EmissionAttribute,
    /// Print the CLI schema for unit classes.
    #[command(after_help = help::examples(UNIT_CLASS_EXAMPLES))]
    UnitClass,
    /// Print the CLI schema for uncertainties.
    #[command(after_help = help::examples(UNCERTAINTY_EXAMPLES))]
    Uncertainty,
    /// Print the CLI schema for company statuses.
    #[command(after_help = help::examples(STATUS_EXAMPLES))]
    Status,
    /// Print the CLI schema for simulations.
    #[command(after_help = help::examples(SIMULATION_EXAMPLES))]
    Simulation,
    /// Print the CLI schema for simulation actions.
    #[command(after_help=help::examples(SIM_ACTION_EXAMPLES))]
    SimulationAction,
    /// Print the CLI schema for simulation groups.
    #[command(after_help=help::examples(SIM_GROUP_EXAMPLES))]
    SimulationGroup,
    /// Print the CLI schema for simulation manipulations.
    #[command(after_help=help::examples(SIM_MANIPULATION_EXAMPLES))]
    SimulationManipulation,
    /// Print the CLI schema for company status groups.
    #[command(after_help = help::examples(STATUS_GROUP_EXAMPLES))]
    StatusGroup,
    /// Print the CLI schema for company status sets.
    #[command(after_help = help::examples(STATUS_SET_EXAMPLES))]
    StatusSet,
    /// Print the CLI schema for company organizational units.
    #[command(after_help = help::examples(ORGANIZATIONAL_UNIT_EXAMPLES))]
    OrganizationalUnit,
}

impl Group {
    pub(crate) fn run(self, terminal: &dyn Terminal) -> Result<(), CliError> {
        let document = match self.command {
            Command::List => list_schema(),
            Command::Target => super::target::schema(),
            Command::TargetSet => super::target_set::schema(),
            Command::Unit => super::unit::schema(),
            Command::UnitClass => super::unit_class::schema(),
            Command::Location => super::location::schema(),
            Command::EmissionKeyword => super::emission_keyword::schema(),
            Command::EmissionFactor => super::emission_factor::schema(),
            Command::Dataset => super::dataset::schema(),
            Command::DatasetVersion => super::dataset_version::schema(),
            Command::Publisher => super::publisher::schema(),
            Command::Publication => super::publication::schema(),
            Command::EmissionUnit => super::emission_unit::schema(),
            Command::MatchingRequest => super::matching_request::schema(),
            Command::MatchingResult => super::matching_result::schema(),
            Command::MatchingDocument => super::matching_document::schema(),
            Command::EmissionAttribute => super::emission_attribute::schema(),
            Command::Formula => super::formula::schema(),
            Command::InventoryLine => super::inventory_line::schema(),
            Command::Comment => super::comment::schema(),
            Command::Document => super::document::schema(),
            Command::RiskUnit => super::risk_unit::schema(),
            Command::RiskResult => super::risk_result::schema(),
            Command::SystemTheme => super::system_theme::schema(),
            Command::Theme => super::theme::schema(),
            Command::Product => super::product::schema(),
            Command::AllocationKey => super::allocation_key::schema(),
            Command::ProductAllocation => super::product_allocation::schema(),
            Command::Uncertainty => super::uncertainty::schema(),
            Command::Status => super::status::schema(),
            Command::Simulation => super::simulation::schema(),
            Command::SimulationAction => super::simulation_action::schema(),
            Command::SimulationGroup => super::simulation_group::schema(),
            Command::SimulationManipulation => super::simulation_manipulation::schema(),
            Command::StatusGroup => super::status_group::schema(),
            Command::StatusSet => super::status_set::schema(),
            Command::ActivityCategory => super::activity_category::schema(),
            Command::ActivityGroup => super::activity_group::schema(),
            Command::RequestItem => super::request_item::schema(),
            Command::Company => super::company::schema(),
            Command::CompanyTemplate => super::company_template::schema(),
            Command::User => super::user::schema(),
            Command::CustomField => super::custom_field::schema(),
            Command::CustomOption => super::custom_option::schema(),
            Command::Benchmark => super::benchmark::schema(),
            Command::BusinessMetric => super::business_metric::schema(),
            Command::BusinessMetricValue => super::business_metric_value::schema(),
            Command::ReportingPeriod => super::reporting_period::schema(),
            Command::Report => super::report::schema(),
            Command::Disclosure => super::disclosure::schema(),
            Command::DisclosureResponse => super::disclosure_response::schema(),
            Command::ReportFile => super::report_file::schema(),
            Command::ReportTemplate => super::report_template::schema(),
            Command::ReportTheme => super::report_theme::schema(),
            Command::InventoryExport => super::inventory_export::schema(),
            Command::Import => super::import::schema(),
            Command::ImportColumnMapping => super::import_column_mapping::schema(),
            Command::ImportAi => super::import_ai::schema(),
            Command::ImportPreview => super::import_preview::schema(),
            Command::ImportSheetMapping => super::import_sheet_mapping::schema(),
            Command::ImportValueMapping => super::import_value_mapping::schema(),
            Command::OrganizationalUnit => super::organizational_unit::schema(),
        };
        let mut bytes = serde_json::to_vec_pretty(&document)
            .map_err(|error| CliError::Input(format!("could not render CLI schema: {error}")))?;
        bytes.push(b'\n');
        terminal.write_bytes(&bytes)
    }
}

#[allow(clippy::too_many_lines)] // The registry lists every schema-enabled resource.
fn list_schema() -> Value {
    json!({
        "schemaVersion": SCHEMA_VERSION,
        "resources": [{
            "name": "activity-category",
            "cardinality": "collection",
            "commands": ["list", "update", "delete", "duplicate"]
        }, {
            "name": "activity-group",
            "cardinality": "collection",
            "commands": ["list", "create", "update", "delete"]
        }, {
            "name": "request-item",
            "cardinality": "collection",
            "commands": ["list", "get", "create", "update", "delete", "email-preview", "send-emails", "set-status", "set-template", "counts", "autogenerate", "set-status-batch", "status-counts"]
        }, {
            "name": "company",
            "cardinality": "collection",
            "commands": ["list", "create", "update"]
        }, {
            "name": "company-template",
            "cardinality": "collection",
            "commands": ["list"]
        }, {
            "name": "user",
            "cardinality": "collection",
            "commands": ["create", "update"]
        }, {
            "name": "custom-field",
            "cardinality": "collection",
            "commands": ["list", "create", "replace", "delete"]
        }, {
            "name": "custom-option",
            "cardinality": "collection",
            "commands": ["list", "create", "create-batch", "replace", "delete"]
        }, {
            "name": "benchmark",
            "cardinality": "singleton",
            "commands": ["read", "create", "update"]
        }, {
            "name": "business-metric", "cardinality": "collection",
            "commands": ["list", "get", "create", "update", "delete"]
        }, {
            "name": "disclosure", "cardinality": "collection", "commands": ["list"]
        }, {
            "name": "disclosure-response", "cardinality": "collection", "commands": ["list", "get", "update"]
        }, {
            "name": "report-file", "cardinality": "collection", "commands": ["list", "presigned-url"]
        }, {
            "name": "report-template", "cardinality": "collection", "commands": ["list"]
        }, {
            "name": "report-theme", "cardinality": "collection", "commands": ["list", "update"]
        }, {
            "name": "inventory-export", "cardinality": "collection", "commands": ["list"]
        }, {
            "name": "import", "cardinality": "collection", "commands": ["list", "get", "status", "create", "update", "create-draft", "link-measurements", "finalize"]
        }, {
            "name": "import-sheet-mapping", "cardinality": "collection", "commands": ["list", "activate", "update"]
        }, {
            "name": "import-column-mapping", "cardinality": "collection", "commands": ["list", "available", "update", "initialize"]
        }, {
            "name": "import-value-mapping", "cardinality": "collection", "commands": ["list", "update", "initialize", "suggest"]
        }, {
            "name": "import-preview", "cardinality": "collection", "commands": ["original", "mapped", "validation-issues"]
        }, {
            "name": "import-ai", "cardinality": "collection", "commands": ["extraction", "entry-measurements", "initialize"]
        }, {
            "name": "business-metric-value", "cardinality": "collection",
            "commands": ["list", "get", "create", "update", "delete", "duplicate", "set-status"]
        }, {
            "name": "reporting-period",
            "cardinality": "collection",
            "commands": ["list", "get", "details", "create", "update", "delete", "duplicate", "duplication-status"]
        }, {
            "name": "report", "cardinality": "collection",
            "commands": ["list", "get", "create", "update", "delete", "presigned-url"]
        }, {
            "name": "target",
            "cardinality": "collection",
            "commands": ["list", "update"]
        }, {
            "name": "target-set",
            "cardinality": "singleton",
            "commands": ["read", "create", "update", "year-range"]
        }, {
            "name": "unit",
            "cardinality": "collection",
            "commands": ["list", "get", "create", "update", "delete"]
        }, {
            "name": "product",
            "cardinality": "collection",
            "commands": ["list", "stats", "create", "update", "duplicate", "set-status"]
        }, {
            "name": "allocation-key",
            "cardinality": "collection",
            "commands": ["list", "stats", "create", "update", "duplicate", "set-status"]
        }, {
            "name": "product-allocation",
            "cardinality": "collection",
            "commands": ["list", "patch", "replace"]
        }, {
            "name": "risk-unit",
            "cardinality": "collection",
            "commands": ["list", "stats", "create", "update", "duplicate"]
        }, {
            "name": "risk-result",
            "cardinality": "collection",
            "commands": ["list"]
        }, {
            "name": "system-theme",
            "cardinality": "collection",
            "commands": ["list", "update"]
        }, {
            "name": "theme",
            "cardinality": "singleton",
            "commands": ["read"]
        }, {
            "name": "comment",
            "cardinality": "collection",
            "commands": ["get", "read-record", "create", "create-batch", "update", "delete", "delete-record"]
        }, {
            "name": "document",
            "cardinality": "collection",
            "commands": ["get", "list", "link", "unlink", "upload", "download"]
        }, {
            "name": "formula",
            "cardinality": "collection",
            "commands": ["list"]
        }, {
            "name": "inventory-line",
            "cardinality": "collection",
            "commands": ["list", "get", "create", "patch", "delete", "reactivate", "duplicate", "remove-status", "patch-batch", "set-status", "emission-details", "lifecycle-cache", "counts"]
        }, {
            "name": "matching-request", "cardinality": "collection", "commands": ["list","get","create","patch","tracking","inspect","start","export"]
        }, {
            "name": "matching-result", "cardinality": "collection", "commands": ["list","get","patch","set-status"]
        }, {
            "name": "matching-document", "cardinality": "lookup", "commands": ["preview"]
        }, {
            "name": "publisher", "cardinality": "collection", "commands": ["list"]
        }, {
            "name": "publication", "cardinality": "collection", "commands": ["list"]
        }, {
            "name": "dataset", "cardinality": "collection", "commands": ["list"]
        }, {
            "name": "dataset-version", "cardinality": "collection", "commands": ["list"]
        }, {
            "name": "emission-unit", "cardinality": "collection", "commands": ["list"]
        }, {
            "name": "emission-factor", "cardinality": "collection", "commands": ["list", "list-connected", "get", "values"]
        }, {
            "name": "emission-keyword", "cardinality": "collection", "commands": ["list"]
        }, {
            "name": "emission-attribute", "cardinality": "collection", "commands": ["list"]
        }, {
            "name": "location",
            "cardinality": "lookup",
            "commands": ["lookup"]
        }, {
            "name": "unit-class",
            "cardinality": "collection",
            "commands": ["list"]
        }, {
            "name": "uncertainty",
            "cardinality": "collection",
            "commands": ["list"]
        }, {
            "name": "status",
            "cardinality": "collection",
            "commands": ["tree", "list"]
        }, {
            "name": "simulation",
            "cardinality": "collection",
            "commands": ["list", "get", "update", "delete", "status", "results", "calculate"]
        }, {
            "name": "simulation-action", "cardinality": "collection",
            "commands": ["list", "get", "create", "update", "delete", "set-status", "templates"]
        }, {
            "name": "simulation-group", "cardinality": "collection",
            "commands": ["list", "get", "create", "update", "delete", "set-status"]
        }, {
            "name": "simulation-manipulation", "cardinality": "collection",
            "commands": ["list", "get", "create", "update", "delete", "set-status"]
        }, {
            "name": "status-group",
            "cardinality": "collection",
            "commands": ["list"]
        }, {
            "name": "status-set",
            "cardinality": "collection",
            "commands": ["list"]
        }, {
            "name": "organizational-unit",
            "cardinality": "collection",
            "commands": ["list", "get", "create", "update", "delete", "count-entries", "duplicate"]
        }]
    })
}

#[cfg(test)]
mod tests {
    use super::list_schema;

    #[test]
    fn list_schema_advertises_available_resources() {
        let schema = list_schema();
        let resources = schema["resources"].as_array().expect("resources array");
        assert!(
            resources
                .iter()
                .any(|resource| resource["name"] == "activity-category")
        );
        assert!(
            resources
                .iter()
                .any(|resource| resource["name"] == "activity-group")
        );
        assert!(
            resources
                .iter()
                .any(|resource| resource["name"] == "company")
        );
        assert!(
            resources
                .iter()
                .any(|resource| resource["name"] == "company-template")
        );
        assert!(
            resources
                .iter()
                .any(|resource| resource["name"] == "benchmark")
        );
        assert!(
            resources
                .iter()
                .any(|resource| resource["name"] == "reporting-period")
        );
        assert!(
            resources
                .iter()
                .any(|resource| resource["name"] == "organizational-unit")
        );
    }
}
