//! Preview documents for bulk matching.
use crate::{
    cli::help::{self, Example},
    error::CliError,
    output::to_value,
};
use cad_api::{
    Client, CompanyScoped, domains::bulk_matching::DocumentPreviewResponse, ids::DocumentId,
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
const PREVIEW: &[Example] = &[Example::new(
    "cad-cli --output json matching-document preview 00000000-0000-0000-0000-000000000001",
    "Preview a document",
)];
#[derive(Debug, Subcommand)]
enum Command {
    /// Preview an uploaded spreadsheet, optionally selecting a sheet and range.
    #[command(after_help=help::examples(PREVIEW))]
    Preview {
        id: DocumentId,
        #[arg(long)]
        sheet_name: Option<String>,
        #[arg(long)]
        range: Option<String>,
    },
}
pub(crate) fn schema() -> Value {
    let mut output = serde_json::to_value(schema_for!(DocumentPreviewResponse)).expect("schema");
    let obj = output.as_object_mut().unwrap();
    obj.remove("$schema");
    let defs = obj.remove("$defs").unwrap_or_else(|| json!({}));
    json!({"$schema":"https://json-schema.org/draft/2020-12/schema","schemaVersion":1,"resource":"matching-document","cardinality":"lookup","commands":{"preview":{"mutates":false,"idArguments":["<document-id>"],"options":[{"name":"--sheet-name"},{"name":"--range"}],"output":output}},"$defs":defs})
}
impl Group {
    pub(crate) async fn run(self, client: &Client<CompanyScoped>) -> Result<Value, CliError> {
        match self.command {
            Command::Preview {
                id,
                sheet_name,
                range,
            } => to_value(
                client
                    .bulk_matching()
                    .preview(id, sheet_name.as_deref(), range.as_deref())
                    .await?,
            ),
        }
    }
}
#[cfg(test)]
mod tests;
