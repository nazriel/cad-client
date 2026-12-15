//! Import value-mapping commands.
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
    domains::imports::{ValueMapping, ValueMappingUpdate},
    ids::{ImportId, ImportValueMappingId},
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
    "cad-cli --output json import-value-mapping list 00000000-0000-0000-0000-000000000001",
    "List value mappings",
)];
const UPDATE: &[Example] = &[Example::new(
    "cad-cli --output json import-value-mapping update 00000000-0000-0000-0000-000000000001 --input values.json",
    "Update value mappings",
)];
const INIT: &[Example] = &[Example::new(
    "cad-cli --output json import-value-mapping initialize 00000000-0000-0000-0000-000000000001",
    "Initialize value mappings",
)];
const SUGGEST: &[Example] = &[Example::new(
    "cad-cli --output json import-value-mapping suggest 00000000-0000-0000-0000-000000000001 00000000-0000-0000-0000-000000000002",
    "Request an AI suggestion",
)];
#[derive(Debug, Args)]
struct SuggestArgs {
    /// Parent import ID.
    import_id: ImportId,
    /// Value-mapping ID.
    mapping_id: ImportValueMappingId,
}
#[derive(Debug, Subcommand)]
enum Command {
    /// List an import's value mappings.
    #[command(after_help=help::examples(LIST))]
    List(IdArgs<ImportId>),
    /// Update mappings from a JSON array --input <file|->.
    #[command(after_help=help::examples(UPDATE))]
    Update(IdInputArgs<ImportId>),
    /// Initialize mappings.
    #[command(after_help=help::examples(INIT))]
    Initialize(IdArgs<ImportId>),
    /// Request an AI suggestion for a mapping.
    #[command(after_help=help::examples(SUGGEST))]
    Suggest(SuggestArgs),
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
    let list = output(schema_for!(Vec<ValueMapping>));
    let item = output(schema_for!(ValueMapping));
    let input = output(schema_for!(Vec<ValueMappingUpdate>));
    json!({"$schema":"https://json-schema.org/draft/2020-12/schema","schemaVersion":1,"resource":"import-value-mapping","cardinality":"collection","commands":{"list":{"idArguments":["<import-id>"],"mutates":false,"output":list},"update":{"idArguments":["<import-id>"],"mutates":true,"input":input,"inputTransport":{"argument":"--input","accepts":["file","stdin"]},"output":list},"initialize":{"idArguments":["<import-id>"],"mutates":true,"output":{"type":"null"}},"suggest":{"idArguments":["<import-id>","<mapping-id>"],"mutates":true,"output":item}},"$defs":defs,"example":[{"id":"00000000-0000-0000-0000-000000000002","values":["mapped value"]}]})
}
impl Group {
    pub(crate) async fn run(
        self,
        context: &CommandContext<'_>,
        client: &Client<CompanyScoped>,
    ) -> Result<Value, CliError> {
        let values = client.import_values();
        match self.command {
            Command::List(args) => to_value(values.list(args.id).await?),
            Command::Update(args) => {
                let input: Vec<ValueMappingUpdate> = context.read_json(&args.input.input)?;
                to_value(values.update(args.id, &input).await?)
            }
            Command::Initialize(args) => to_value(values.initialize(args.id).await?),
            Command::Suggest(args) => {
                to_value(values.suggest(args.import_id, args.mapping_id).await?)
            }
        }
    }
}
#[cfg(test)]
mod tests;
