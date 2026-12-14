//! Cursor-paginated inventory export commands.
use crate::{
    app::context::CommandContext,
    cli::{
        args::InputArgs,
        help::{self, Example},
    },
    error::CliError,
    output::to_value,
};
use cad_api::{
    Client, CompanyScoped,
    domains::reports::{InventoryExportInput, InventoryExportPage},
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
    "cad-cli --output json inventory-export list --input filters.json",
    "Fetch one export page using JSON filters",
)];
#[derive(Debug, Subcommand)]
enum Command {
    /// Fetch a cursor-paginated inventory export from JSON --input <file|->.
    #[command(after_help=help::examples(LIST))]
    List(InputArgs),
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
    let input = output(schema_for!(InventoryExportInput));
    let page = output(schema_for!(InventoryExportPage));
    json!({"$schema":"https://json-schema.org/draft/2020-12/schema","schemaVersion":1,"resource":"inventory-export","cardinality":"collection","commands":{"list":{"mutates":false,"input":input,"inputTransport":{"argument":"--input","accepts":["file","stdin"]},"output":page}},"$defs":defs,"example":{"limit":100}})
}
impl Group {
    pub(crate) async fn run(
        self,
        context: &CommandContext<'_>,
        client: &Client<CompanyScoped>,
    ) -> Result<Value, CliError> {
        match self.command {
            Command::List(args) => {
                let input: InventoryExportInput = context.read_json(&args.input)?;
                to_value(client.inventory_exports().list(&input).await?)
            }
        }
    }
}
#[cfg(test)]
mod tests;
