//! Commands for individual company targets.
use crate::{
    app::context::CommandContext,
    cli::{
        args::IdInputArgs,
        help::{self, Example},
    },
    error::CliError,
    output::to_value,
};
use cad_api::{
    Client, CompanyScoped,
    domains::targets::{Target, TargetInput},
    ids::TargetId,
};
use clap::{Args, Subcommand};
use schemars::schema_for;
use serde_json::{Map, Value, json};

#[derive(Debug, Args)]
#[command(arg_required_else_help = true)]
pub struct Group {
    #[command(subcommand)]
    pub(crate) command: Command,
}
const LIST: &[Example] = &[Example::new(
    "cad-cli --output json target list",
    "List the company's targets",
)];
const UPDATE: &[Example] = &[Example::new(
    "cad-cli target update 00000000-0000-0000-0000-000000000001 --input target.json",
    "Update a target using its ID",
)];
#[derive(Debug, Subcommand)]
pub(crate) enum Command {
    /// List individual targets in the company's target set.
    #[command(after_help = help::examples(LIST))]
    List,
    /// Update an individual target from ID-free JSON --input <file|->.
    #[command(after_help = help::examples(UPDATE))]
    Update(IdInputArgs<TargetId>),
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
    let targets = output(schema_for!(Vec<Target>));
    let target = output(schema_for!(Target));
    let target_input = output(schema_for!(TargetInput));
    json!({"$schema":"https://json-schema.org/draft/2020-12/schema", "schemaVersion":1, "resource":"target", "cardinality":"collection", "commands":{
        "list":{"mutates":false,"output":targets},
        "update":{"mutates":true,"idArgument":"<target-id>","input":target_input,"inputTransport":{"argument":"--input", "accepts":["file","stdin"]},"output":target}
    },"$defs":defs,"serverManagedFields":["id"],"examples":{
        "update":{"targetMetric":"PERCENT_REDUCTION_PER_YEAR","targetValue":3.0}
    }})
}
impl Group {
    pub(crate) async fn run(
        self,
        context: &CommandContext<'_>,
        client: &Client<CompanyScoped>,
    ) -> Result<Value, CliError> {
        let targets = client.targets();
        match self.command {
            Command::List => to_value(targets.list().await?),
            Command::Update(args) => {
                let input: TargetInput = context.read_json(&args.input.input)?;
                to_value(targets.update(args.id, &input).await?)
            }
        }
    }
}
#[cfg(test)]
mod tests;
