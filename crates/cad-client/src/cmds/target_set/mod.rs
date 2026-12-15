//! Commands for the company target set.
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
    domains::targets::{TargetSet, TargetSetInput, TargetYearRange},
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
const READ: &[Example] = &[Example::new(
    "cad-cli --output json target-set read",
    "Read the company's target set",
)];
const CREATE: &[Example] = &[Example::new(
    "cad-cli --output json target-set create",
    "Create the default target set",
)];
const UPDATE: &[Example] = &[Example::new(
    "cad-cli target-set update --input target-set.json",
    "Update the target set from JSON",
)];
const RANGE: &[Example] = &[Example::new(
    "cad-cli --output json target-set year-range",
    "Read the allowed target-year range",
)];
#[derive(Debug, Subcommand)]
pub(crate) enum Command {
    /// Read the company's target set.
    #[command(after_help = help::examples(READ))]
    Read,
    /// Create the default target set; fails if one already exists.
    #[command(after_help = help::examples(CREATE))]
    Create,
    /// Update the target set from ID-free JSON --input <file|->.
    #[command(after_help = help::examples(UPDATE))]
    Update(InputArgs),
    /// Read the allowed target-year range.
    #[command(after_help = help::examples(RANGE))]
    YearRange,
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
    let set = output(schema_for!(TargetSet));
    let input = output(schema_for!(TargetSetInput));
    let range = output(schema_for!(TargetYearRange));
    json!({"$schema":"https://json-schema.org/draft/2020-12/schema", "schemaVersion":1, "resource":"target-set", "cardinality":"singleton", "commands":{
        "read":{"mutates":false,"output":set},
        "create":{"mutates":true,"output":set},
        "update":{"mutates":true,"input":input,"inputTransport":{"argument":"--input", "accepts":["file","stdin"]},"output":set},
        "year-range":{"mutates":false,"output":range}
    },"$defs":defs,"serverManagedFields":["id"],"examples":{
        "update":{"companySize":"SME","targetType":"CUSTOM","targetTerm":"NEAR_TERM","reportingPeriodId":null,"targetYear":2030,"position":0}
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
            Command::Read => to_value(targets.read_set().await?),
            Command::Create => to_value(targets.create_set().await?),
            Command::Update(args) => {
                let input: TargetSetInput = context.read_json(&args.input)?;
                to_value(targets.update_set(&input).await?)
            }
            Command::YearRange => to_value(targets.year_range().await?),
        }
    }
}
#[cfg(test)]
mod tests;
