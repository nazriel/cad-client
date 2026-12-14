//! Import record commands.
use crate::{
    app::context::CommandContext,
    cli::{
        args::{IdArgs, IdInputArgs, InputArgs},
        help::{self, Example},
    },
    error::CliError,
    output::to_value,
};
use cad_api::{
    Client, CompanyScoped,
    domains::imports::{
        Import, ImportCreate, ImportFinalize, ImportLinkMeasurements, ImportMessage, ImportStatus,
        ImportUpdate, ImportsPage,
    },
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
const LIST: &[Example] = &[Example::new(
    "cad-cli --output json import list --page 1 --limit 25",
    "List a page of imports",
)];
const GET: &[Example] = &[Example::new(
    "cad-cli --output json import get 00000000-0000-0000-0000-000000000001",
    "Read an import",
)];
const STATUS: &[Example] = &[Example::new(
    "cad-cli --output json import status 00000000-0000-0000-0000-000000000001",
    "Read import status",
)];
const CREATE: &[Example] = &[Example::new(
    "cad-cli --output json import create --input import.json",
    "Create an import",
)];
const UPDATE: &[Example] = &[Example::new(
    "cad-cli --output json import update 00000000-0000-0000-0000-000000000001 --input patch.json",
    "Partially update an import",
)];
const DRAFT: &[Example] = &[Example::new(
    "cad-cli --output json import create-draft 00000000-0000-0000-0000-000000000001",
    "Create draft entries",
)];
const LINK: &[Example] = &[Example::new(
    "cad-cli --output json import link-measurements 00000000-0000-0000-0000-000000000001 --input measurements.json",
    "Link existing measurements",
)];
const FINALIZE: &[Example] = &[Example::new(
    "cad-cli --output json import finalize 00000000-0000-0000-0000-000000000001 --input finalize.json --yes",
    "Finalize an import",
)];
#[derive(Debug, Args)]
struct ListArgs {
    /// One-based page number.
    #[arg(long,default_value_t=1,value_parser=clap::value_parser!(u64).range(1..))]
    page: u64,
    /// Page size, at most 250.
    #[arg(long,default_value_t=25,value_parser=clap::value_parser!(u64).range(1..=250))]
    limit: u64,
    /// Platform-native ordering expression.
    #[arg(long)]
    order: Option<String>,
}
#[derive(Debug, Subcommand)]
enum Command {
    /// List a page of imports.
    #[command(after_help=help::examples(LIST))]
    List(ListArgs),
    /// Get an import by ID.
    #[command(after_help=help::examples(GET))]
    Get(IdArgs<ImportId>),
    /// Read current processing status.
    #[command(after_help=help::examples(STATUS))]
    Status(IdArgs<ImportId>),
    /// Create an import from JSON --input <file|->.
    #[command(after_help=help::examples(CREATE))]
    Create(InputArgs),
    /// Partially update an import from JSON --input <file|->.
    #[command(after_help=help::examples(UPDATE))]
    Update(IdInputArgs<ImportId>),
    /// Create draft entries for an import.
    #[command(after_help=help::examples(DRAFT))]
    CreateDraft(IdArgs<ImportId>),
    /// Link measurements from JSON --input <file|->.
    #[command(after_help=help::examples(LINK))]
    LinkMeasurements(IdInputArgs<ImportId>),
    /// Finalize an import after confirmation, using JSON options.
    #[command(after_help=help::examples(FINALIZE))]
    Finalize(IdInputArgs<ImportId>),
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
    let page = output(schema_for!(ImportsPage));
    let item = output(schema_for!(Import));
    let status = output(schema_for!(ImportStatus));
    let create = output(schema_for!(ImportCreate));
    let update = output(schema_for!(ImportUpdate));
    let finalize = output(schema_for!(ImportFinalize));
    let link = output(schema_for!(ImportLinkMeasurements));
    let message = output(schema_for!(ImportMessage));
    json!({"$schema":"https://json-schema.org/draft/2020-12/schema","schemaVersion":1,"resource":"import","cardinality":"collection","commands":{
 "list":{"mutates":false,"options":[{"name":"--page","minimum":1,"default":1},{"name":"--limit","minimum":1,"maximum":250,"default":25},{"name":"--order","type":"string"}],"output":page},
 "get":{"mutates":false,"idArgument":"<id>","output":item},"status":{"mutates":false,"idArgument":"<id>","output":status},
 "create":{"mutates":true,"input":create,"inputTransport":{"argument":"--input","accepts":["file","stdin"]},"output":item},
 "update":{"mutates":true,"idArgument":"<id>","input":update,"inputTransport":{"argument":"--input","accepts":["file","stdin"]},"output":item},
 "create-draft":{"mutates":true,"idArgument":"<id>","output":{"type":"null"}},
 "link-measurements":{"mutates":true,"idArgument":"<id>","input":link,"inputTransport":{"argument":"--input","accepts":["file","stdin"]},"output":message},
 "finalize":{"mutates":true,"idArgument":"<id>","confirmationRequired":true,"input":finalize,"inputTransport":{"argument":"--input","accepts":["file","stdin"]},"output":{"type":"null"}}},
 "$defs":defs,"serverManagedFields":["id"],"example":{"factorMapping":"AI_DOCUMENT_SCREENING","documentIds":[]}})
}
impl Group {
    pub(crate) async fn run(
        self,
        context: &CommandContext<'_>,
        client: &Client<CompanyScoped>,
    ) -> Result<Value, CliError> {
        let imports = client.imports();
        match self.command {
            Command::List(args) => to_value(
                imports
                    .list(args.page, args.limit, args.order.as_deref())
                    .await?,
            ),
            Command::Get(args) => to_value(imports.get(args.id).await?),
            Command::Status(args) => to_value(imports.status(args.id).await?),
            Command::Create(args) => {
                let input: ImportCreate = context.read_json(&args.input)?;
                to_value(imports.create(&input).await?)
            }
            Command::Update(args) => {
                let input: ImportUpdate = context.read_json(&args.input.input)?;
                to_value(imports.update(args.id, &input).await?)
            }
            Command::CreateDraft(args) => to_value(imports.create_draft(args.id).await?),
            Command::LinkMeasurements(args) => {
                let input: ImportLinkMeasurements = context.read_json(&args.input.input)?;
                to_value(imports.link_measurements(args.id, &input).await?)
            }
            Command::Finalize(args) => {
                let input: ImportFinalize = context.read_json(&args.input.input)?;
                context.confirm("Finalize this import?")?;
                to_value(imports.finalize(args.id, &input).await?)
            }
        }
    }
}
#[cfg(test)]
mod tests;
