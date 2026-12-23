//! Create users in the selected company.

use crate::app::context::CommandContext;
use crate::cli::args::{IdInputArgs, InputArgs};
use crate::cli::help::{self, Example};
use crate::error::CliError;
use crate::output::to_value;
use cad_api::domains::users::{CreatedUser, UpdatedUser, UserCreate};
use cad_api::ids::UserId;
use cad_api::{Client, CompanyScoped};
use clap::{Args, Subcommand};
use schemars::schema_for;
use serde_json::{Value, json};

#[derive(Debug, Args)]
#[command(arg_required_else_help = true)]
pub struct Group {
    #[command(subcommand)]
    pub(crate) command: Command,
}

const CREATE_EXAMPLES: &[Example] = &[Example::new(
    "cad-cli user create --input user.json",
    "Create a user in the selected company from JSON",
)];

const UPDATE_EXAMPLES: &[Example] = &[Example::new(
    "cad-cli user update 00000000-0000-0000-0000-000000000001 --input user.json",
    "Replace a user's editable fields",
)];

#[derive(Debug, Subcommand)]
pub(crate) enum Command {
    /// Create a user in the selected company from JSON --input <file|->.
    #[command(after_help = help::examples(CREATE_EXAMPLES))]
    Create(InputArgs),
    /// Replace a user's editable fields from JSON --input <file|->.
    #[command(after_help = help::examples(UPDATE_EXAMPLES))]
    Update(IdInputArgs<UserId>),
}

pub(crate) fn schema() -> Value {
    let mut input = serde_json::to_value(schema_for!(UserCreate)).expect("schema serializes");
    let mut output = serde_json::to_value(schema_for!(CreatedUser)).expect("schema serializes");
    let mut updated = serde_json::to_value(schema_for!(UpdatedUser)).expect("schema serializes");
    let mut defs = serde_json::Map::new();
    for value in [&mut input, &mut output, &mut updated] {
        let obj = value.as_object_mut().expect("schema object");
        obj.remove("$schema");
        if let Some(Value::Object(additions)) = obj.remove("$defs") {
            for (name, def) in additions {
                if let Some(previous) = defs.insert(name, def.clone()) {
                    assert_eq!(previous, def);
                }
            }
        }
    }
    json!({
        "$schema": "https://json-schema.org/draft/2020-12/schema",
        "schemaVersion": 1, "resource": "user", "cardinality": "collection",
        "commands": {"create": {"mutates": true, "input": input,
            "inputTransport": {"argument": "--input", "accepts": ["file", "stdin"]}, "output": output},
            "update": {"mutates": true, "idArgument": "<id>", "input": input,
            "inputTransport": {"argument": "--input", "accepts": ["file", "stdin"]}, "output": updated}},
        "$defs": defs,
        "example": {"firstName": "Ada", "lastName": "Lovelace", "email": "ada@example.com",
            "isAdmin": false, "isReadonly": false, "isReadonlyLimited": false, "language": "EN"}
    })
}

impl Group {
    pub(crate) async fn run(
        self,
        context: &CommandContext<'_>,
        client: &Client<CompanyScoped>,
    ) -> Result<Value, CliError> {
        match self.command {
            Command::Update(args) => {
                let input: UserCreate = context.read_json(&args.input.input)?;
                to_value(client.update_user(args.id, &input).await?)
            }
            Command::Create(args) => {
                let input: UserCreate = context.read_json(&args.input)?;
                to_value(client.create_user(&input).await?)
            }
        }
    }
}

#[cfg(test)]
mod tests;
