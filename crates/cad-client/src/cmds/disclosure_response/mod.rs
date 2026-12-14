//! Commands for disclosure responses.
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
    domains::reports::{DisclosureResponse, DisclosureResponseInput},
    ids::DisclosureResponseId,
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
    "cad-cli --output json disclosure-response list",
    "List disclosure responses",
)];
const GET: &[Example] = &[Example::new(
    "cad-cli --output json disclosure-response get 00000000-0000-0000-0000-000000000001",
    "Get one resource",
)];
const UPDATE: &[Example] = &[Example::new(
    "cad-cli --output json disclosure-response update 00000000-0000-0000-0000-000000000001 --input input.json",
    "Update from JSON",
)];
#[derive(Debug, Subcommand)]
enum Command {
    /// List disclosure responses.
    #[command(after_help=help::examples(LIST))]
    List,
    /// Get one disclosure response.
    #[command(after_help=help::examples(GET))]
    Get(IdArgs<DisclosureResponseId>),
    /// Update from ID-free JSON --input <file|->.
    #[command(after_help=help::examples(UPDATE))]
    Update(IdInputArgs<DisclosureResponseId>),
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
    let list = output(schema_for!(Vec<DisclosureResponse>));
    let item = output(schema_for!(DisclosureResponse));
    let input = output(schema_for!(DisclosureResponseInput));
    let mut commands = json!({"list":{"mutates":false,"output":list},"update":{"mutates":true,"idArgument":"<id>","input":input,"inputTransport":{"argument":"--input","accepts":["file","stdin"]},"output":item}});
    commands["get"] = json!({"mutates":false,"idArgument":"<id>","output":item});
    json!({"$schema":"https://json-schema.org/draft/2020-12/schema","schemaVersion":1,"resource":"disclosure-response","cardinality":"collection","commands":commands,"$defs":defs,"serverManagedFields":["id"],"example":{"response":"Response text"}})
}
impl Group {
    pub(crate) async fn run(
        self,
        context: &CommandContext<'_>,
        client: &Client<CompanyScoped>,
    ) -> Result<Value, CliError> {
        let catalog = client.report_catalog();
        match self.command {
            Command::List => to_value(catalog.responses().await?),
            Command::Get(args) => to_value(catalog.response(args.id).await?),
            Command::Update(args) => {
                let input: DisclosureResponseInput = context.read_json(&args.input.input)?;
                to_value(catalog.update_response(args.id, &input).await?)
            }
        }
    }
}
#[cfg(test)]
mod tests;
