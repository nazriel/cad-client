//! Import preview and validation commands.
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
    domains::imports::{MappedPreview, OriginalPreview, ValidationIssues},
    ids::ImportId,
};
use clap::{Args, Subcommand};
use schemars::schema_for;
use serde_json::{Map, Value, json};
#[derive(Debug, Args)]
#[command(arg_required_else_help = true)]
pub struct Group {
    #[command(subcommand)]
    command: Command,
}
const ORIGINAL: &[Example] = &[Example::new(
    "cad-cli --output json import-preview original 00000000-0000-0000-0000-000000000001",
    "Read the original spreadsheet preview",
)];
const MAPPED: &[Example] = &[Example::new(
    "cad-cli --output json import-preview mapped 00000000-0000-0000-0000-000000000001 --page 1 --limit 25",
    "Read a page of mapped rows",
)];
const ISSUES: &[Example] = &[Example::new(
    "cad-cli --output json import-preview validation-issues 00000000-0000-0000-0000-000000000001",
    "Read validation issues",
)];
#[derive(Debug, Args)]
struct PageArgs {
    /// Import ID.
    id: ImportId,
    /// One-based page.
    #[arg(long,default_value_t=1,value_parser=clap::value_parser!(u64).range(1..))]
    page: u64,
    /// Page size, at most 250.
    #[arg(long,default_value_t=25,value_parser=clap::value_parser!(u64).range(1..=250))]
    limit: u64,
}
#[derive(Debug, Subcommand)]
enum Command {
    /// Read original preview data.
    #[command(after_help=help::examples(ORIGINAL))]
    Original(IdArgs<ImportId>),
    /// Read a page of mapped preview data.
    #[command(after_help=help::examples(MAPPED))]
    Mapped(PageArgs),
    /// Read validation issues.
    #[command(after_help=help::examples(ISSUES))]
    ValidationIssues(IdArgs<ImportId>),
}
pub(crate) fn schema() -> Value {
    let mut defs = Map::new();
    let mut output = |schema: schemars::Schema| {
        let mut value = serde_json::to_value(schema).expect("schema");
        let obj = value.as_object_mut().expect("object");
        obj.remove("$schema");
        if let Some(Value::Object(items)) = obj.remove("$defs") {
            for (name, def) in items {
                if let Some(old) = defs.insert(name.clone(), def.clone()) {
                    assert_eq!(old, def, "conflicting schema definition {name}");
                }
            }
        }
        value
    };
    let original = output(schema_for!(OriginalPreview));
    let mapped = output(schema_for!(MappedPreview));
    let issues = output(schema_for!(ValidationIssues));
    json!({"$schema":"https://json-schema.org/draft/2020-12/schema","schemaVersion":1,"resource":"import-preview","cardinality":"collection","commands":{"original":{"idArguments":["<import-id>"],"mutates":false,"output":original},"mapped":{"idArguments":["<import-id>"],"mutates":false,"options":[{"name":"--page","minimum":1,"default":1},{"name":"--limit","minimum":1,"maximum":250,"default":25}],"output":mapped},"validation-issues":{"idArguments":["<import-id>"],"mutates":false,"output":issues}},"$defs":defs})
}
impl Group {
    pub(crate) async fn run(self, client: &Client<CompanyScoped>) -> Result<Value, CliError> {
        let preview = client.import_preview();
        match self.command {
            Command::Original(args) => to_value(preview.original(args.id).await?),
            Command::Mapped(args) => {
                to_value(preview.mapped(args.id, args.page, args.limit).await?)
            }
            Command::ValidationIssues(args) => to_value(preview.validation_issues(args.id).await?),
        }
    }
}
#[cfg(test)]
mod tests;
