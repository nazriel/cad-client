//! Import AI extraction commands.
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
    domains::imports::{AiEntryMeasurement, AiExtraction},
    ids::{DocumentId, ImportId},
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
const GET: &[Example] = &[Example::new(
    "cad-cli --output json import-ai extraction 00000000-0000-0000-0000-000000000001",
    "Read AI extraction results",
)];
const ENTRIES: &[Example] = &[Example::new(
    "cad-cli --output json import-ai entry-measurements 00000000-0000-0000-0000-000000000001",
    "List entry-to-measurement links",
)];
const INIT: &[Example] = &[Example::new(
    "cad-cli --output json import-ai initialize 00000000-0000-0000-0000-000000000001",
    "Initialize AI extraction",
)];
#[derive(Debug, Args)]
struct ExtractionArgs {
    /// Import ID.
    id: ImportId,
    /// Optional source document ID.
    #[arg(long)]
    document_id: Option<DocumentId>,
}
#[derive(Debug, Subcommand)]
enum Command {
    /// Read AI extraction results.
    #[command(after_help=help::examples(GET))]
    Extraction(ExtractionArgs),
    /// List AI entry-to-measurement links.
    #[command(after_help=help::examples(ENTRIES))]
    EntryMeasurements(IdArgs<ImportId>),
    /// Initialize AI extraction.
    #[command(after_help=help::examples(INIT))]
    Initialize(IdArgs<ImportId>),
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
    let extraction = output(schema_for!(AiExtraction));
    let entries = output(schema_for!(Vec<AiEntryMeasurement>));
    json!({"$schema":"https://json-schema.org/draft/2020-12/schema","schemaVersion":1,"resource":"import-ai","cardinality":"collection","commands":{"extraction":{"idArguments":["<import-id>"],"mutates":false,"options":[{"name":"--document-id"}],"output":extraction},"entry-measurements":{"idArguments":["<import-id>"],"mutates":false,"output":entries},"initialize":{"idArguments":["<import-id>"],"mutates":true,"output":{"type":"null"}}},"$defs":defs})
}
impl Group {
    pub(crate) async fn run(self, client: &Client<CompanyScoped>) -> Result<Value, CliError> {
        let preview = client.import_preview();
        match self.command {
            Command::Extraction(args) => {
                to_value(preview.ai_extraction(args.id, args.document_id).await?)
            }
            Command::EntryMeasurements(args) => {
                to_value(preview.ai_entry_measurements(args.id).await?)
            }
            Command::Initialize(args) => to_value(preview.initialize_ai(args.id).await?),
        }
    }
}
#[cfg(test)]
mod tests;
