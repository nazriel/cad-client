//! Command groups exposed by the CLI.

pub mod activity_category;
pub mod activity_group;
pub mod allocation_key;
pub mod benchmark;
pub mod business_metric;
pub mod business_metric_value;
pub mod comment;
pub mod company;
pub mod company_template;
pub mod custom_field;
pub mod custom_option;
pub mod disclosure;
pub mod disclosure_response;
pub mod document;
pub mod formula;
pub mod generate;
pub mod import;
pub mod risk_result;
pub mod risk_unit;
pub mod system_theme;
pub mod theme;
pub mod user;

pub mod product;
pub mod product_allocation;

pub mod dataset;
pub mod dataset_version;
pub mod emission_attribute;
pub mod emission_factor;
pub mod emission_keyword;
pub mod emission_unit;
pub mod import_ai;
pub mod import_column_mapping;
pub mod import_preview;
pub mod import_sheet_mapping;
pub mod import_value_mapping;
pub mod inventory_export;
pub mod inventory_line;
pub mod location;
pub mod matching_document;
pub mod matching_request;
pub mod matching_result;
pub mod organizational_unit;
pub mod publication;
pub mod publisher;
pub mod report;
pub mod report_file;
pub mod report_template;
pub mod report_theme;
pub mod reporting_period;
pub mod request_item;
pub mod schema;
pub mod simulation;
pub mod simulation_action;
pub mod simulation_group;
pub mod simulation_manipulation;
pub mod status;
pub mod status_group;
pub mod status_set;
pub mod target;
pub mod target_set;
pub mod uncertainty;
pub mod unit;
pub mod unit_class;
pub mod update;
pub mod r#use;

use std::time::Duration;

use clap::Subcommand;
use serde_json::Value;

use crate::app::context::CommandContext;
use crate::app::platform::Platform;
use crate::cli::help::{self, Example};
use crate::config::Environment;
use crate::error::CliError;
use crate::support::terminal::Terminal;

const COMPLETIONS_EXAMPLES: &[Example] = &[
    Example::new(
        "cad-cli completions zsh > \"${fpath[1]}/_cad-cli\"",
        "Install zsh completions",
    ),
    Example::new(
        "cad-cli completions bash > /usr/local/etc/bash_completion.d/cad-cli",
        "Install bash completions",
    ),
    Example::new(
        "cad-cli completions fish > ~/.config/fish/completions/cad-cli.fish",
        "Install fish completions",
    ),
    Example::new(
        "cad-cli completions zsh",
        "Print the zsh script, e.g. to load it with `source <(cad-cli completions zsh)` in ~/.zshrc",
    ),
];

const MAN_EXAMPLES: &[Example] = &[Example::new(
    "cad-cli man > /usr/local/share/man/man1/cad-cli.1",
    "Install the manual page",
)];

/// Top-level `cad-cli` command.
#[derive(Debug, Subcommand)]
pub enum Command {
    /// Show and switch the active profile, log in, and choose the company.
    ///
    /// Without a subcommand it lists the profiles, sorted by name, one row
    /// each: `name`, `url`, `active`, `account` (who the login is for: the
    /// e-mail, else the user ID, empty without a login), `companyId` and
    /// `companyName`. `active` marks the profile `use profile` last switched
    /// to. The line on stderr names the profile commands use now and why;
    /// it differs from the active one when `--profile`, `CAD_PROFILE` or a
    /// server given with `--server-url` or `CAD_SERVER_URL` picks another. It
    /// makes no request.
    ///
    /// `use profile <name>` creates, switches to, logs in to and forgets a
    /// profile. `use company <name|id>` chooses the company the profile acts
    /// on, and `use --check` shows, with the server, what a command would use.
    Use(r#use::Group),
    /// Manage the company's activity categories.
    ActivityCategory(activity_category::Group),
    /// Manage the company's activity groups.
    ActivityGroup(activity_group::Group),
    /// Read and update the company benchmark.
    Benchmark(benchmark::Group),
    /// Manage business metrics.
    BusinessMetric(business_metric::Group),
    /// Manage business metric values.
    BusinessMetricValue(business_metric_value::Group),
    /// Inspect and create companies available to the current API key.
    Company(company::Group),
    /// Inspect reusable company templates available to the current API key.
    CompanyTemplate(company_template::Group),
    /// Create users in the selected company.
    User(user::Group),
    /// Manage company data requests.
    RequestItem(request_item::Group),
    /// Manage reporting periods and duplication jobs.
    ReportingPeriod(reporting_period::Group),
    /// Read and mutate inventory lines.
    InventoryLine(inventory_line::Group),
    /// Fetch cursor-paginated inventory exports.
    InventoryExport(inventory_export::Group),
    /// Manage import records and processing status.
    Import(import::Group),
    /// List inventory measurement formulas.
    Formula(formula::Group),
    /// Manage record comments.
    Comment(comment::Group),
    /// Manage risk-unit.
    RiskUnit(risk_unit::Group),
    /// Manage risk-result.
    RiskResult(risk_result::Group),
    /// Manage system-theme.
    SystemTheme(system_theme::Group),
    /// Manage theme.
    Theme(theme::Group),
    /// Manage product.
    Product(product::Group),
    /// Manage allocation-key.
    AllocationKey(allocation_key::Group),
    /// Manage product-allocation.
    ProductAllocation(product_allocation::Group),
    /// Inspect and initialize import AI extraction.
    ImportAi(import_ai::Group),
    /// Inspect import previews and validation issues.
    ImportPreview(import_preview::Group),
    /// Manage import column mappings.
    ImportColumnMapping(import_column_mapping::Group),
    /// Manage import sheet mappings.
    ImportSheetMapping(import_sheet_mapping::Group),
    /// Manage import value mappings.
    ImportValueMapping(import_value_mapping::Group),
    /// Manage the company's organizational units.
    OrganizationalUnit(organizational_unit::Group),
    /// Upload and download supporting documents.
    Document(document::Group),
    /// Manage custom fields.
    CustomField(custom_field::Group),
    /// Manage options belonging to custom fields.
    CustomOption(custom_option::Group),
    /// Create and inspect generated reports.
    Report(report::Group),
    /// List report disclosures.
    Disclosure(disclosure::Group),
    /// Manage disclosure responses.
    DisclosureResponse(disclosure_response::Group),
    /// List report files and obtain download URLs.
    ReportFile(report_file::Group),
    /// List report templates.
    ReportTemplate(report_template::Group),
    /// Manage report themes.
    ReportTheme(report_theme::Group),
    /// List company statuses and view their hierarchy.
    Status(status::Group),
    /// Manage simulations and inspect their results.
    Simulation(simulation::Group),
    /// Manage simulation actions and templates.
    SimulationAction(simulation_action::Group),
    /// Manage simulation groups.
    SimulationGroup(simulation_group::Group),
    /// Manage simulation manipulations.
    SimulationManipulation(simulation_manipulation::Group),
    /// List company status groups.
    StatusGroup(status_group::Group),
    /// List company status sets.
    StatusSet(status_set::Group),
    /// Manage individual company targets.
    Target(target::Group),
    /// Manage the company's target set.
    TargetSet(target_set::Group),
    /// Manage measurement units.
    Unit(unit::Group),
    /// List unit classes.
    UnitClass(unit_class::Group),
    /// Resolve a geographic location.
    Location(location::Group),
    /// List emission factor keywords.
    EmissionKeyword(emission_keyword::Group),
    /// List emission factor summaries.
    EmissionFactor(emission_factor::Group),
    /// List emission factor datasets.
    Dataset(dataset::Group),
    /// List emission factor dataset versions.
    DatasetVersion(dataset_version::Group),
    /// List emission factor publishers.
    Publisher(publisher::Group),
    /// List emission factor publications.
    Publication(publication::Group),
    /// List emission factor units.
    EmissionUnit(emission_unit::Group),
    /// Manage bulk-matching requests.
    MatchingRequest(matching_request::Group),
    /// Manage bulk-matching results.
    MatchingResult(matching_result::Group),
    /// Preview bulk-matching documents.
    MatchingDocument(matching_document::Group),
    /// List emission factor attributes.
    EmissionAttribute(emission_attribute::Group),
    /// List uncertainty classifications.
    Uncertainty(uncertainty::Group),
    /// Print a machine-readable schema for a CLI resource.
    Schema(schema::Group),
    /// Print a shell completion script that also completes IDs from the platform.
    ///
    /// The script is the registration for dynamic completion and is identical
    /// to the output of `COMPLETE=<shell> cad-cli`: on Tab, the shell asks
    /// `cad-cli` for candidates. Commands, options and values come from the
    /// command definition; `--company-id` and reporting-period IDs come from
    /// the platform, using the same `CAD_*` configuration as any other command.
    /// Platform answers are cached for an hour and are never fetched for longer
    /// than two seconds; without credentials or a reachable server those IDs
    /// are simply not offered. Set `CAD_CLI_COMPLETE_OFFLINE=1` to use only the
    /// cache. Loading the script at shell startup keeps it in step with
    /// upgrades.
    #[command(after_help = help::examples(COMPLETIONS_EXAMPLES))]
    Completions(generate::CompletionsArgs),
    /// Print the manual page in roff format.
    #[command(after_help = help::examples(MAN_EXAMPLES))]
    Man,
    /// Update cad-cli to the latest release.
    Update(update::UpdateArgs),
}

impl Command {
    /// Whether the background check for a newer release may run alongside
    /// this command.
    ///
    /// The generated artefacts are redirected into files and must stay
    /// byte-for-byte reproducible, and `update` reports on releases itself.
    pub(crate) const fn checks_for_updates(&self) -> bool {
        !matches!(
            self,
            Self::Schema(_) | Self::Completions(_) | Self::Man | Self::Update(_)
        )
    }

    #[allow(clippy::too_many_lines)] // Central dispatch enumerates every command.
    pub(crate) fn into_invocation(self) -> Invocation {
        match self {
            Self::ActivityCategory(group) => {
                Invocation::Online(OnlineCommand::ActivityCategory(group))
            }
            Self::ActivityGroup(group) => Invocation::Online(OnlineCommand::ActivityGroup(group)),
            Self::Benchmark(group) => Invocation::Online(OnlineCommand::Benchmark(group)),
            Self::BusinessMetric(group) => Invocation::Online(OnlineCommand::BusinessMetric(group)),
            Self::BusinessMetricValue(group) => {
                Invocation::Online(OnlineCommand::BusinessMetricValue(group))
            }
            Self::Company(group) => Invocation::Online(OnlineCommand::Company(group)),
            Self::User(group) => Invocation::Online(OnlineCommand::User(group)),
            Self::CompanyTemplate(group) => {
                Invocation::Online(OnlineCommand::CompanyTemplate(group))
            }
            Self::RequestItem(group) => Invocation::Online(OnlineCommand::RequestItem(group)),
            Self::ReportingPeriod(group) => {
                Invocation::Online(OnlineCommand::ReportingPeriod(group))
            }
            Self::InventoryLine(group) => Invocation::Online(OnlineCommand::InventoryLine(group)),
            Self::InventoryExport(group) => {
                Invocation::Online(OnlineCommand::InventoryExport(group))
            }
            Self::Import(group) => Invocation::Online(OnlineCommand::Import(group)),
            Self::Formula(group) => Invocation::Online(OnlineCommand::Formula(group)),
            Self::Comment(group) => Invocation::Online(OnlineCommand::Comment(group)),
            Self::RiskUnit(group) => Invocation::Online(OnlineCommand::RiskUnit(group)),
            Self::RiskResult(group) => Invocation::Online(OnlineCommand::RiskResult(group)),
            Self::SystemTheme(group) => Invocation::Online(OnlineCommand::SystemTheme(group)),
            Self::Theme(group) => Invocation::Online(OnlineCommand::Theme(group)),
            Self::Product(group) => Invocation::Online(OnlineCommand::Product(group)),
            Self::AllocationKey(group) => Invocation::Online(OnlineCommand::AllocationKey(group)),
            Self::ProductAllocation(group) => {
                Invocation::Online(OnlineCommand::ProductAllocation(group))
            }
            Self::ImportAi(group) => Invocation::Online(OnlineCommand::ImportAi(group)),
            Self::ImportPreview(group) => Invocation::Online(OnlineCommand::ImportPreview(group)),
            Self::ImportColumnMapping(group) => {
                Invocation::Online(OnlineCommand::ImportColumnMapping(group))
            }
            Self::ImportSheetMapping(group) => {
                Invocation::Online(OnlineCommand::ImportSheetMapping(group))
            }
            Self::ImportValueMapping(group) => {
                Invocation::Online(OnlineCommand::ImportValueMapping(group))
            }
            Self::OrganizationalUnit(group) => {
                Invocation::Online(OnlineCommand::OrganizationalUnit(group))
            }
            Self::Document(group) => Invocation::Online(OnlineCommand::Document(group)),
            Self::CustomField(group) => Invocation::Online(OnlineCommand::CustomField(group)),
            Self::CustomOption(group) => Invocation::Online(OnlineCommand::CustomOption(group)),
            Self::Report(group) => Invocation::Online(OnlineCommand::Report(group)),
            Self::Disclosure(group) => Invocation::Online(OnlineCommand::Disclosure(group)),
            Self::DisclosureResponse(group) => {
                Invocation::Online(OnlineCommand::DisclosureResponse(group))
            }
            Self::ReportFile(group) => Invocation::Online(OnlineCommand::ReportFile(group)),
            Self::ReportTemplate(group) => Invocation::Online(OnlineCommand::ReportTemplate(group)),
            Self::ReportTheme(group) => Invocation::Online(OnlineCommand::ReportTheme(group)),
            Self::Status(group) => Invocation::Online(OnlineCommand::Status(group)),
            Self::Simulation(group) => Invocation::Online(OnlineCommand::Simulation(group)),
            Self::SimulationAction(group) => {
                Invocation::Online(OnlineCommand::SimulationAction(group))
            }
            Self::SimulationGroup(group) => {
                Invocation::Online(OnlineCommand::SimulationGroup(group))
            }
            Self::SimulationManipulation(group) => {
                Invocation::Online(OnlineCommand::SimulationManipulation(group))
            }
            Self::StatusGroup(group) => Invocation::Online(OnlineCommand::StatusGroup(group)),
            Self::StatusSet(group) => Invocation::Online(OnlineCommand::StatusSet(group)),
            Self::Target(group) => Invocation::Online(OnlineCommand::Target(group)),
            Self::TargetSet(group) => Invocation::Online(OnlineCommand::TargetSet(group)),
            Self::Unit(group) => Invocation::Online(OnlineCommand::Unit(group)),
            Self::UnitClass(group) => Invocation::Online(OnlineCommand::UnitClass(group)),
            Self::Location(group) => Invocation::Online(OnlineCommand::Location(group)),
            Self::EmissionKeyword(group) => {
                Invocation::Online(OnlineCommand::EmissionKeyword(group))
            }
            Self::EmissionFactor(group) => Invocation::Online(OnlineCommand::EmissionFactor(group)),
            Self::Dataset(group) => Invocation::Online(OnlineCommand::Dataset(group)),
            Self::DatasetVersion(group) => Invocation::Online(OnlineCommand::DatasetVersion(group)),
            Self::Publisher(group) => Invocation::Online(OnlineCommand::Publisher(group)),
            Self::Publication(group) => Invocation::Online(OnlineCommand::Publication(group)),
            Self::EmissionUnit(group) => Invocation::Online(OnlineCommand::EmissionUnit(group)),
            Self::MatchingRequest(group) => {
                Invocation::Online(OnlineCommand::MatchingRequest(group))
            }
            Self::MatchingResult(group) => Invocation::Online(OnlineCommand::MatchingResult(group)),
            Self::MatchingDocument(group) => {
                Invocation::Online(OnlineCommand::MatchingDocument(group))
            }
            Self::EmissionAttribute(group) => {
                Invocation::Online(OnlineCommand::EmissionAttribute(group))
            }
            Self::Uncertainty(group) => Invocation::Online(OnlineCommand::Uncertainty(group)),
            Self::Schema(group) => Invocation::Offline(OfflineCommand::Schema(group)),
            Self::Completions(args) => Invocation::Offline(OfflineCommand::Completions(args)),
            Self::Man => Invocation::Offline(OfflineCommand::Man),
            Self::Update(args) => Invocation::Standalone(StandaloneCommand::Update(args)),
            Self::Use(group) => Invocation::Use(group),
        }
    }
}

/// Whether an invocation needs the platform at all.
///
/// Splitting this out at the type level is what lets the bootstrap dispatch the
/// offline commands before it resolves configuration, without a match arm that
/// can never be taken.
pub(crate) enum Invocation {
    /// Runs without a server, credentials, or any local input file.
    Offline(OfflineCommand),
    /// Needs neither the platform nor its configuration, but returns data in
    /// the selected output format like an online command.
    Standalone(StandaloneCommand),
    /// Manages the profiles and their stored logins: it must not resolve
    /// credentials the way an online command does.
    Use(r#use::Group),
    Online(OnlineCommand),
}

pub(crate) enum StandaloneCommand {
    Update(update::UpdateArgs),
}

impl StandaloneCommand {
    pub(crate) async fn run(
        self,
        context: &CommandContext<'_>,
        environment: &impl Environment,
        request_timeout: Duration,
    ) -> Result<update::Report, CliError> {
        match self {
            Self::Update(args) => args.run(context, environment, request_timeout).await,
        }
    }
}

pub(crate) enum OfflineCommand {
    Schema(schema::Group),
    Completions(generate::CompletionsArgs),
    Man,
}

impl OfflineCommand {
    /// Writes an artefact that is already in its final form, so it bypasses the
    /// `--output` formats entirely.
    pub(crate) fn run(self, terminal: &dyn Terminal) -> Result<(), CliError> {
        match self {
            Self::Schema(group) => group.run(terminal),
            Self::Completions(args) => args.run(terminal),
            Self::Man => generate::man(terminal),
        }
    }
}

/// Every command that needs the platform, session-level and company-scoped
/// alike.
///
/// The two tiers are not separate types: what distinguishes them is which
/// resource the arm asks [`Platform`] for. A group that takes a company-scoped
/// client or an `SdkAdapter` cannot be run without scoping, because scoping is
/// the only way to obtain either.
pub(crate) enum OnlineCommand {
    ActivityCategory(activity_category::Group),
    ActivityGroup(activity_group::Group),
    Benchmark(benchmark::Group),
    BusinessMetric(business_metric::Group),
    BusinessMetricValue(business_metric_value::Group),
    Company(company::Group),
    CompanyTemplate(company_template::Group),
    User(user::Group),
    ReportingPeriod(reporting_period::Group),
    RequestItem(request_item::Group),
    InventoryLine(inventory_line::Group),
    InventoryExport(inventory_export::Group),
    Import(import::Group),
    Formula(formula::Group),
    Comment(comment::Group),
    RiskUnit(risk_unit::Group),
    RiskResult(risk_result::Group),
    SystemTheme(system_theme::Group),
    Theme(theme::Group),
    Product(product::Group),
    AllocationKey(allocation_key::Group),
    ProductAllocation(product_allocation::Group),
    ImportAi(import_ai::Group),
    ImportPreview(import_preview::Group),
    ImportColumnMapping(import_column_mapping::Group),
    ImportSheetMapping(import_sheet_mapping::Group),
    ImportValueMapping(import_value_mapping::Group),
    OrganizationalUnit(organizational_unit::Group),
    Document(document::Group),
    CustomField(custom_field::Group),
    CustomOption(custom_option::Group),
    Report(report::Group),
    Disclosure(disclosure::Group),
    DisclosureResponse(disclosure_response::Group),
    ReportFile(report_file::Group),
    ReportTemplate(report_template::Group),
    ReportTheme(report_theme::Group),
    Status(status::Group),
    Simulation(simulation::Group),
    SimulationAction(simulation_action::Group),
    SimulationGroup(simulation_group::Group),
    SimulationManipulation(simulation_manipulation::Group),
    StatusGroup(status_group::Group),
    StatusSet(status_set::Group),
    Target(target::Group),
    TargetSet(target_set::Group),
    Unit(unit::Group),
    UnitClass(unit_class::Group),
    Location(location::Group),
    EmissionKeyword(emission_keyword::Group),
    EmissionFactor(emission_factor::Group),
    Dataset(dataset::Group),
    DatasetVersion(dataset_version::Group),
    Publisher(publisher::Group),
    Publication(publication::Group),
    EmissionUnit(emission_unit::Group),
    MatchingRequest(matching_request::Group),
    MatchingResult(matching_result::Group),
    MatchingDocument(matching_document::Group),
    EmissionAttribute(emission_attribute::Group),
    Uncertainty(uncertainty::Group),
}

impl OnlineCommand {
    /// Whether the command acts on a company, and so is refused when none is
    /// selected. The session-level groups work on whatever the key can reach.
    pub(crate) const fn is_status_tree(&self) -> bool {
        matches!(
            self,
            Self::Status(status::Group {
                command: status::Command::Tree
            })
        )
    }

    pub(crate) const fn needs_company(&self) -> bool {
        !matches!(self, Self::Company(_) | Self::CompanyTemplate(_))
    }

    pub(crate) async fn run(
        self,
        context: &CommandContext<'_>,
        platform: &Platform,
    ) -> Result<Value, CliError> {
        match self {
            Self::ActivityCategory(group) => group.run(context, platform.scoped()?.client()).await,
            Self::ActivityGroup(group) => group.run(context, platform.scoped()?.client()).await,
            Self::Benchmark(group) => group.run(context, platform.scoped()?.client()).await,
            Self::BusinessMetric(group) => group.run(context, platform.scoped()?.client()).await,
            Self::BusinessMetricValue(group) => {
                group.run(context, platform.scoped()?.client()).await
            }
            // Session-level commands neither prompt nor read local input, so
            // they ignore the [`CommandContext`].
            Self::Company(group) => group.run(context, platform.connected()).await,
            Self::CompanyTemplate(group) => group.run(platform.connected()).await,
            Self::User(group) => group.run(context, platform.scoped()?.client()).await,
            Self::ReportingPeriod(group) => group.run(context, &platform.scoped()?).await,
            Self::RequestItem(group) => group.run(context, platform.scoped()?.client()).await,
            Self::InventoryLine(group) => group.run(context, platform.scoped()?.client()).await,
            Self::InventoryExport(group) => group.run(context, platform.scoped()?.client()).await,
            Self::Import(group) => group.run(context, platform.scoped()?.client()).await,
            Self::Formula(group) => group.run(platform.scoped()?.client()).await,
            Self::Comment(group) => group.run(context, platform.scoped()?.client()).await,
            Self::RiskUnit(group) => group.run(context, platform.scoped()?.client()).await,
            Self::RiskResult(group) => group.run(platform.scoped()?.client()).await,
            Self::SystemTheme(group) => group.run(context, platform.scoped()?.client()).await,
            Self::Theme(group) => group.run(platform.scoped()?.client()).await,
            Self::Product(group) => group.run(context, platform.scoped()?.client()).await,
            Self::AllocationKey(group) => group.run(context, platform.scoped()?.client()).await,
            Self::ProductAllocation(group) => group.run(context, platform.scoped()?.client()).await,
            Self::ImportAi(group) => group.run(platform.scoped()?.client()).await,
            Self::ImportPreview(group) => group.run(platform.scoped()?.client()).await,
            Self::ImportColumnMapping(group) => {
                group.run(context, platform.scoped()?.client()).await
            }
            Self::ImportSheetMapping(group) => {
                group.run(context, platform.scoped()?.client()).await
            }
            Self::ImportValueMapping(group) => {
                group.run(context, platform.scoped()?.client()).await
            }
            Self::OrganizationalUnit(group) => {
                group.run(context, platform.scoped()?.client()).await
            }
            Self::Document(group) => {
                let sdk = platform.scoped()?;
                let company_id = sdk.company_id();
                group.run(context, &sdk, sdk.client(), company_id).await
            }
            Self::CustomField(group) => group.run(context, platform.scoped()?.client()).await,
            Self::CustomOption(group) => group.run(context, platform.scoped()?.client()).await,
            Self::Report(group) => group.run(context, &platform.scoped()?).await,
            Self::Disclosure(group) => group.run(platform.scoped()?.client()).await,
            Self::DisclosureResponse(group) => {
                group.run(context, platform.scoped()?.client()).await
            }
            Self::ReportFile(group) => group.run(platform.scoped()?.client()).await,
            Self::ReportTemplate(group) => group.run(platform.scoped()?.client()).await,
            Self::ReportTheme(group) => group.run(context, platform.scoped()?.client()).await,
            Self::Status(group) => group.run(platform.scoped()?.client()).await,
            Self::Simulation(group) => group.run(context, platform.scoped()?.client()).await,
            Self::SimulationAction(group) => group.run(context, platform.scoped()?.client()).await,
            Self::SimulationGroup(group) => group.run(context, platform.scoped()?.client()).await,
            Self::SimulationManipulation(group) => {
                group.run(context, platform.scoped()?.client()).await
            }
            Self::StatusGroup(group) => group.run(platform.scoped()?.client()).await,
            Self::StatusSet(group) => group.run(platform.scoped()?.client()).await,
            Self::Target(group) => group.run(context, platform.scoped()?.client()).await,
            Self::TargetSet(group) => group.run(context, platform.scoped()?.client()).await,
            Self::Unit(group) => group.run(context, platform.scoped()?.client()).await,
            Self::UnitClass(group) => group.run(platform.scoped()?.client()).await,
            Self::Location(group) => group.run(platform.scoped()?.client()).await,
            Self::EmissionKeyword(group) => group.run(platform.scoped()?.client()).await,
            Self::EmissionFactor(group) => group.run(platform.scoped()?.client()).await,
            Self::Dataset(group) => group.run(platform.scoped()?.client()).await,
            Self::DatasetVersion(group) => group.run(platform.scoped()?.client()).await,
            Self::Publisher(group) => group.run(platform.scoped()?.client()).await,
            Self::Publication(group) => group.run(platform.scoped()?.client()).await,
            Self::EmissionUnit(group) => group.run(platform.scoped()?.client()).await,
            Self::MatchingRequest(group) => group.run(context, platform.scoped()?.client()).await,
            Self::MatchingResult(group) => group.run(context, platform.scoped()?.client()).await,
            Self::MatchingDocument(group) => group.run(platform.scoped()?.client()).await,
            Self::EmissionAttribute(group) => group.run(platform.scoped()?.client()).await,
            Self::Uncertainty(group) => group.run(platform.scoped()?.client()).await,
        }
    }
}
