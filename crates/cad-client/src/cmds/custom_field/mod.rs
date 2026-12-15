use clap::{Args, Subcommand};

use cad_api::domains::DeleteResult;
use cad_api::domains::tags::custom_fields::{
    CustomField, CustomFieldCreate, CustomFieldReplacement,
};
use cad_api::ids::CustomFieldId;

use cad_api::{Client, CompanyScoped};

use crate::cli::args::{IdArgs, IdInputArgs, InputArgs};
use crate::cli::help::{self, Example};
use crate::error::CliError;
use crate::output::to_value;

pub(crate) fn schema() -> serde_json::Value {
    use schemars::schema_for;
    use serde_json::{Map, Value, json};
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
    let list = output(schema_for!(Vec<CustomField>));
    let field = output(schema_for!(CustomField));
    let create = output(schema_for!(CustomFieldCreate));
    let replacement = output(schema_for!(CustomFieldReplacement));
    let deleted = output(schema_for!(DeleteResult<CustomFieldId>));
    let transport = json!({"argument":"--input", "accepts":["file","stdin"]});
    json!({"$schema":"https://json-schema.org/draft/2020-12/schema", "schemaVersion":1, "resource":"custom-field", "cardinality":"collection", "commands":{
        "list":{"mutates":false,"output":list},
        "create":{"mutates":true,"input":create,"inputTransport":transport,"output":field},
        "replace":{"mutates":true,"idArgument":"<id>","input":replacement,"inputTransport":transport,"output":field},
        "delete":{"mutates":true,"idArgument":"<id>","confirmation":true,"output":deleted}
    },"$defs":defs,"serverManagedFields":["id"],"examples":{"create":{"name":"Region","position":0}}})
}

#[derive(Debug, Args)]
#[command(arg_required_else_help = true)]
pub struct Group {
    #[command(subcommand)]
    pub(crate) command: Command,
}

const LIST_EXAMPLES: &[Example] = &[Example::new(
    "cad-cli custom-field list",
    "List the custom fields in display order",
)];

const CREATE_EXAMPLES: &[Example] = &[Example::new(
    "cad-cli custom-field create --input field.json",
    "Create a custom field from a file",
)];

const REPLACE_EXAMPLES: &[Example] = &[Example::new(
    "cad-cli custom-field replace 00000000-0000-0000-0000-000000000002 --input field.json",
    "Replace every property of a custom field",
)];

const DELETE_EXAMPLES: &[Example] = &[
    Example::new(
        "cad-cli custom-field delete 00000000-0000-0000-0000-000000000002",
        "Delete a custom field after a confirmation prompt",
    ),
    Example::new(
        "cad-cli custom-field delete 00000000-0000-0000-0000-000000000002 --yes",
        "Delete without prompting, e.g. from a script",
    ),
];

#[derive(Debug, Subcommand)]
pub(crate) enum Command {
    /// List custom fields ordered by position.
    #[command(after_help = help::examples(LIST_EXAMPLES))]
    List,
    /// Create a custom field from JSON input.
    #[command(after_help = help::examples(CREATE_EXAMPLES))]
    Create(InputArgs),
    /// Fully replace a custom field from JSON input.
    #[command(after_help = help::examples(REPLACE_EXAMPLES))]
    Replace(IdInputArgs<CustomFieldId>),
    /// Delete a custom field.
    #[command(after_help = help::examples(DELETE_EXAMPLES))]
    Delete(IdArgs<CustomFieldId>),
}

impl Group {
    pub(crate) async fn run(
        self,
        context: &crate::app::context::CommandContext<'_>,
        client: &Client<CompanyScoped>,
    ) -> Result<serde_json::Value, CliError> {
        let custom_fields = client.custom_fields();
        match self.command {
            Command::List => to_value(crate::exec::custom_fields::prepare(
                custom_fields.list().await?,
            )),
            Command::Create(args) => {
                let input: CustomFieldCreate = context.read_json(&args.input)?;
                to_value(custom_fields.create(&input).await?)
            }
            Command::Replace(args) => {
                let input: CustomFieldReplacement = context.read_json(&args.input.input)?;
                to_value(custom_fields.replace(args.id, &input).await?)
            }
            Command::Delete(args) => {
                context.confirm("Delete this custom field?")?;
                to_value(custom_fields.delete(args.id).await?)
            }
        }
    }
}

#[cfg(test)]
mod tests;
