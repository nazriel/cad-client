//! Import column-mapping commands.
use crate::{
    app::context::CommandContext,
    cli::{
        args::{IdArgs, IdInputArgs},
        help::{self, Example},
    },
    error::CliError,
    output::to_value,
};
use cad_api::{
    Client, CompanyScoped,
    domains::imports::{AvailableColumns, ColumnMapping, ColumnMappingsInput},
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
    "cad-cli --output json import-column-mapping list 00000000-0000-0000-0000-000000000001",
    "List column mappings",
)];
const AVAILABLE: &[Example] = &[Example::new(
    "cad-cli --output json import-column-mapping available 00000000-0000-0000-0000-000000000001",
    "List available destination columns",
)];
const UPDATE: &[Example] = &[Example::new(
    "cad-cli --output json import-column-mapping update 00000000-0000-0000-0000-000000000001 --input columns.json",
    "Update column mappings",
)];
const INIT: &[Example] = &[Example::new(
    "cad-cli --output json import-column-mapping initialize 00000000-0000-0000-0000-000000000001",
    "Initialize column mappings",
)];
#[derive(Debug, Subcommand)]
enum Command {
    /// List an import's column mappings.
    #[command(after_help=help::examples(LIST))]
    List(IdArgs<ImportId>),
    /// List available destination columns.
    #[command(after_help=help::examples(AVAILABLE))]
    Available(IdArgs<ImportId>),
    /// Update mappings from JSON --input <file|->.
    #[command(after_help=help::examples(UPDATE))]
    Update(IdInputArgs<ImportId>),
    /// Initialize mappings.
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
    let list = output(schema_for!(Vec<ColumnMapping>));
    let available = output(schema_for!(AvailableColumns));
    let input = output(schema_for!(ColumnMappingsInput));
    json!({"$schema":"https://json-schema.org/draft/2020-12/schema","schemaVersion":1,"resource":"import-column-mapping","cardinality":"collection","commands":{"list":{"idArguments":["<import-id>"],"mutates":false,"output":list},"available":{"idArguments":["<import-id>"],"mutates":false,"output":available},"update":{"idArguments":["<import-id>"],"mutates":true,"input":input,"inputTransport":{"argument":"--input","accepts":["file","stdin"]},"output":list},"initialize":{"idArguments":["<import-id>"],"mutates":true,"output":{"type":"null"}}},"$defs":defs,"example":{"columnMappings":[{"originalColumnName":"Amount","mappedColumnName":"volumeOrConsumption","valueMappingType":null}]}})
}
impl Group {
    pub(crate) async fn run(
        self,
        context: &CommandContext<'_>,
        client: &Client<CompanyScoped>,
    ) -> Result<Value, CliError> {
        let columns = client.import_columns();
        match self.command {
            Command::List(args) => to_value(columns.list(args.id).await?),
            Command::Available(args) => to_value(columns.available(args.id).await?),
            Command::Update(args) => {
                let input: ColumnMappingsInput = context.read_json(&args.input.input)?;
                to_value(columns.update(args.id, &input).await?)
            }
            Command::Initialize(args) => to_value(columns.initialize(args.id).await?),
        }
    }
}
#[cfg(test)]
mod tests;
