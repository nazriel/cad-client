//! Commands for generated report files.
use crate::{
    cli::{
        args::IdArgs,
        help::{self, Example},
    },
    error::CliError,
    output::to_value,
};
use cad_api::{
    Client, CompanyScoped,
    domains::reports::{ReportDownload, ReportFile},
    ids::{ReportFileId, ReportId},
};
use clap::{Args, Subcommand};
use schemars::schema_for;
use serde_json::{Value, json};
#[derive(Debug, Args)]
#[command(arg_required_else_help = true)]
pub struct Group {
    #[command(subcommand)]
    command: Command,
}
const LIST: &[Example] = &[Example::new(
    "cad-cli --output json report-file list 00000000-0000-0000-0000-000000000001",
    "List files for a report",
)];
const URL: &[Example] = &[Example::new(
    "cad-cli --output json report-file presigned-url 00000000-0000-0000-0000-000000000001",
    "Obtain a temporary download URL",
)];
#[derive(Debug, Subcommand)]
enum Command {
    /// List files for a report ID.
    #[command(after_help=help::examples(LIST))]
    List(IdArgs<ReportId>),
    /// Get a temporary presigned download URL for a file.
    #[command(after_help=help::examples(URL))]
    PresignedUrl(IdArgs<ReportFileId>),
}
pub(crate) fn schema() -> Value {
    let mut list = serde_json::to_value(schema_for!(Vec<ReportFile>)).expect("schema");
    let obj = list.as_object_mut().expect("object");
    obj.remove("$schema");
    let defs = obj.remove("$defs").unwrap_or_else(|| json!({}));
    let mut url = serde_json::to_value(schema_for!(ReportDownload)).expect("schema");
    url.as_object_mut().expect("object").remove("$schema");
    json!({"$schema":"https://json-schema.org/draft/2020-12/schema","schemaVersion":1,"resource":"report-file","cardinality":"collection","commands":{"list":{"mutates":false,"idArgument":"<report-id>","output":list},"presigned-url":{"mutates":false,"idArgument":"<file-id>","output":url}},"$defs":defs})
}
impl Group {
    pub(crate) async fn run(self, client: &Client<CompanyScoped>) -> Result<Value, CliError> {
        let catalog = client.report_catalog();
        match self.command {
            Command::List(args) => to_value(catalog.files(args.id).await?),
            Command::PresignedUrl(args) => to_value(catalog.file_url(args.id).await?),
        }
    }
}
#[cfg(test)]
mod tests;
