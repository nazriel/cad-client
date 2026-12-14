//! Commands for measurement units.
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
    domains::{
        DeleteResult,
        units::{Unit, UnitInput},
    },
    ids::UnitId,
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
    "cad-cli --output json unit list --name-equals kg",
    "List units with an exact name",
)];
const GET: &[Example] = &[Example::new(
    "cad-cli --output json unit get 00000000-0000-0000-0000-000000000001",
    "Get a unit by ID",
)];
const CREATE: &[Example] = &[Example::new(
    "cad-cli --output json unit create --input unit.json",
    "Create a unit from JSON",
)];
const UPDATE: &[Example] = &[Example::new(
    "cad-cli --output json unit update 00000000-0000-0000-0000-000000000001 --input unit.json",
    "Update a unit from JSON",
)];
const DELETE: &[Example] = &[Example::new(
    "cad-cli unit delete 00000000-0000-0000-0000-000000000001 --yes",
    "Delete a unit without prompting",
)];
#[derive(Debug, Args)]
struct ListArgs {
    /// Filter by exact name on the server.
    #[arg(long)]
    name_equals: Option<String>,
}
#[derive(Debug, Subcommand)]
enum Command {
    /// List units, optionally filtering by exact name.
    #[command(after_help = help::examples(LIST))]
    List(ListArgs),
    /// Get a unit by ID.
    #[command(after_help = help::examples(GET))]
    Get(IdArgs<UnitId>),
    /// Create a unit from JSON --input <file|->.
    #[command(after_help = help::examples(CREATE))]
    Create(InputArgs),
    /// Update a unit from ID-free JSON --input <file|->.
    #[command(after_help = help::examples(UPDATE))]
    Update(IdInputArgs<UnitId>),
    /// Delete a unit after confirmation.
    #[command(after_help = help::examples(DELETE))]
    Delete(IdArgs<UnitId>),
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
    let units = output(schema_for!(Vec<Unit>));
    let unit = output(schema_for!(Unit));
    let input = output(schema_for!(UnitInput));
    let deleted = output(schema_for!(DeleteResult<UnitId>));
    json!({"$schema":"https://json-schema.org/draft/2020-12/schema","schemaVersion":1,"resource":"unit","cardinality":"collection","commands":{
        "list":{"mutates":false,"filter":{"argument":"--name-equals","applied":"server"},"output":units},
        "get":{"mutates":false,"idArgument":"<id>","output":unit},
        "create":{"mutates":true,"input":input,"inputTransport":{"argument":"--input","accepts":["file","stdin"]},"output":unit},
        "update":{"mutates":true,"idArgument":"<id>","input":input,"inputTransport":{"argument":"--input","accepts":["file","stdin"]},"output":unit},
        "delete":{"mutates":true,"idArgument":"<id>","confirmationRequired":true,"output":deleted}
    },"$defs":defs,"serverManagedFields":["id","unitClassId","companyId","compoundReference"],"example":{"name":"kg","sequence":0,"visible":true}})
}
impl Group {
    pub(crate) async fn run(
        self,
        context: &CommandContext<'_>,
        client: &Client<CompanyScoped>,
    ) -> Result<Value, CliError> {
        let units = client.units();
        match self.command {
            Command::List(args) => to_value(units.list(args.name_equals.as_deref()).await?),
            Command::Get(args) => to_value(units.get(args.id).await?),
            Command::Create(args) => {
                let input: UnitInput = context.read_json(&args.input)?;
                to_value(units.create(&input).await?)
            }
            Command::Update(args) => {
                let input: UnitInput = context.read_json(&args.input.input)?;
                to_value(units.update(args.id, &input).await?)
            }
            Command::Delete(args) => {
                context.confirm("Delete this unit?")?;
                to_value(units.delete(args.id).await?)
            }
        }
    }
}
#[cfg(test)]
mod tests;
