mod create;

use cad_api::domains::{
    DeleteResult,
    reports::{
        Report, ReportCreate, ReportDownload, ReportFileType, ReportType, ReportUpdate,
        ReportWithProgress,
    },
};
use cad_api::ids::ReportId;
use clap::{Args, Subcommand};
use schemars::schema_for;
use serde_json::{Map, Value, json};

use crate::adapters::sdk::SdkAdapter;
use crate::app::context::CommandContext;
use crate::cli::args::{IdArgs, IdInputArgs};
use crate::cli::help::{self, Example};
use crate::error::CliError;
use crate::exec::reports::prepare_reports;
use crate::output::to_value;

#[derive(Debug, Args)]
#[command(arg_required_else_help = true)]
pub struct Group {
    #[command(subcommand)]
    pub(crate) command: Command,
}

const LIST_EXAMPLES: &[Example] = &[
    Example::new("cad-cli report list", "List reports, newest first"),
    Example::new(
        "cad-cli report list --include-snapshots",
        "Include reports generated from snapshots",
    ),
];

const GET_EXAMPLES: &[Example] = &[Example::new(
    "cad-cli report get 00000000-0000-0000-0000-000000000001",
    "Show one report and its progress",
)];

const CREATE_EXAMPLES: &[Example] = &[
    Example::new(
        "cad-cli report create --input report.json",
        "Start a report and print it right away",
    ),
    Example::new(
        "cad-cli report create --input report.json --wait",
        "Wait until the report is generated",
    ),
    Example::new(
        "cad-cli report create --input report.json --wait --poll-interval 5s",
        "Check the report every five seconds while waiting",
    ),
];
const UPDATE_EXAMPLES: &[Example] = &[Example::new(
    "cad-cli report update 00000000-0000-0000-0000-000000000001 --input report.json",
    "Update a report",
)];
const DELETE_EXAMPLES: &[Example] = &[Example::new(
    "cad-cli report delete 00000000-0000-0000-0000-000000000001 --yes",
    "Delete a report without prompting",
)];
const URL_EXAMPLES: &[Example] = &[Example::new(
    "cad-cli --output json report presigned-url 00000000-0000-0000-0000-000000000001 --report-type GHG_PROTOCOL --file-type PDF",
    "Obtain a temporary report download URL",
)];
#[derive(Debug, Args)]
pub(crate) struct ReportUrlArgs {
    /// Report ID.
    id: ReportId,
    /// Report type, as a platform enum value.
    #[arg(long)]
    report_type: String,
    /// File type: PDF, XLSX, DOCX or JSON.
    #[arg(long)]
    file_type: String,
}

#[derive(Debug, Subcommand)]
pub(crate) enum Command {
    /// List reports ordered from newest to oldest.
    #[command(after_help = help::examples(LIST_EXAMPLES))]
    List(ListOptions),
    /// Get one report and its progress counters.
    #[command(after_help = help::examples(GET_EXAMPLES))]
    Get(IdArgs<ReportId>),
    /// Create a report from JSON input.
    #[command(after_help = help::examples(CREATE_EXAMPLES))]
    Create(create::Options),
    /// Update a report using ID-free JSON input.
    #[command(after_help = help::examples(UPDATE_EXAMPLES))]
    Update(IdInputArgs<ReportId>),
    /// Delete a report after confirmation.
    #[command(after_help = help::examples(DELETE_EXAMPLES))]
    Delete(IdArgs<ReportId>),
    /// Obtain a temporary presigned report download URL.
    #[command(after_help = help::examples(URL_EXAMPLES))]
    PresignedUrl(ReportUrlArgs),
}

pub(crate) fn schema() -> Value {
    let mut defs = Map::new();
    let mut output = |schema: schemars::Schema| {
        let mut value = serde_json::to_value(schema).expect("schema is serializable");
        let obj = value.as_object_mut().expect("schema is an object");
        obj.remove("$schema");
        if let Some(Value::Object(items)) = obj.remove("$defs") {
            for (name, def) in items {
                if let Some(existing) = defs.insert(name.clone(), def.clone()) {
                    assert_eq!(existing, def, "conflicting schema definition {name}");
                }
            }
        }
        value
    };
    let list = output(schema_for!(Vec<ReportWithProgress>));
    let progress = output(schema_for!(ReportWithProgress));
    let report = output(schema_for!(Report));
    let create = output(schema_for!(ReportCreate));
    let update = output(schema_for!(ReportUpdate));
    let deleted = output(schema_for!(DeleteResult<ReportId>));
    let download = output(schema_for!(ReportDownload));
    let report_type = output(schema_for!(ReportType));
    let file_type = output(schema_for!(ReportFileType));
    json!({"$schema":"https://json-schema.org/draft/2020-12/schema","schemaVersion":1,"resource":"report","cardinality":"collection","commands":{
        "list":{"mutates":false,"filter":{"argument":"--include-snapshots","applied":"locally"},"output":list},
        "get":{"mutates":false,"idArgument":"<id>","output":progress},
        "create":{"mutates":true,"input":create,"inputTransport":{"argument":"--input","accepts":["file","stdin"]},"waitOption":"--wait","output":{"anyOf":[report,progress]}},
        "update":{"mutates":true,"idArgument":"<id>","input":update,"inputTransport":{"argument":"--input","accepts":["file","stdin"]},"output":report},
        "delete":{"mutates":true,"idArgument":"<id>","confirmationRequired":true,"output":deleted},
        "presigned-url":{"mutates":false,"idArgument":"<id>","options":[{"name":"--report-type","schema":report_type},{"name":"--file-type","schema":file_type}],"output":download}
    },"$defs":defs,"serverManagedFields":["id"],"example":{"name":"Report","organizationalUnitId":"00000000-0000-0000-0000-000000000001","reportingPeriodId":"00000000-0000-0000-0000-000000000002","baseReportingPeriodId":"00000000-0000-0000-0000-000000000003","reportType":"GHG_PROTOCOL","language":"EN_GB"}})
}

#[derive(Debug, Args)]
pub(crate) struct ListOptions {
    /// Also show snapshot-generated reports. The API returns the full list, so
    /// this filter and the newest-first ordering are applied locally.
    #[arg(long)]
    pub(crate) include_snapshots: bool,
}

impl Group {
    /// Listing and reading are one SDK call each and go straight to the client;
    /// only `create --wait` needs the port it is tested against.
    pub(crate) async fn run(
        self,
        context: &CommandContext<'_>,
        sdk: &SdkAdapter,
    ) -> Result<Value, CliError> {
        match self.command {
            Command::List(options) => {
                let reports = sdk.client().reports().list().await?;
                to_value(prepare_reports(reports, options.include_snapshots))
            }
            Command::Get(args) => {
                let report = sdk.client().reports().get(args.id).await?;
                to_value(report)
            }
            Command::Create(options) => create::run(options, context, sdk).await,
            Command::Update(args) => {
                let input: ReportUpdate = context.read_json(&args.input.input)?;
                to_value(sdk.client().reports().update(args.id, &input).await?)
            }
            Command::Delete(args) => {
                context.confirm("Delete this report?")?;
                to_value(sdk.client().reports().delete(args.id).await?)
            }
            Command::PresignedUrl(args) => {
                let report_type: ReportType = serde_json::from_value(json!(args.report_type))
                    .map_err(|error| CliError::Input(format!("invalid report type: {error}")))?;
                let file_type: ReportFileType = serde_json::from_value(json!(args.file_type))
                    .map_err(|error| CliError::Input(format!("invalid file type: {error}")))?;
                to_value(
                    sdk.client()
                        .report_catalog()
                        .report_url(args.id, report_type, file_type)
                        .await?,
                )
            }
        }
    }
}

#[cfg(test)]
mod tests;
