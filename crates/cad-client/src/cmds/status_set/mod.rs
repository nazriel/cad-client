//! List company status sets.
use crate::{
    cli::help::{self, Example},
    error::CliError,
    output::to_value,
};
use cad_api::{Client, CompanyScoped, domains::statuses::StatusSet};
use clap::{Args, Subcommand};
use schemars::schema_for;
use serde_json::{Value, json};

#[derive(Debug, Args)]
#[command(arg_required_else_help = true)]
pub struct Group {
    #[command(subcommand)]
    command: Command,
}
const LIST: &[Example] = &[Example::new(
    "cad-cli --output json status-set list",
    "List company status sets as JSON",
)];
#[derive(Debug, Subcommand)]
enum Command {
    /// List the company's status sets.
    #[command(after_help = help::examples(LIST))]
    List,
}
pub(crate) fn schema() -> Value {
    let mut output =
        serde_json::to_value(schema_for!(Vec<StatusSet>)).expect("schema is serializable");
    let obj = output.as_object_mut().expect("schema is an object");
    obj.remove("$schema");
    let defs = obj.remove("$defs").unwrap_or_else(|| json!({}));
    json!({"$schema":"https://json-schema.org/draft/2020-12/schema", "schemaVersion":1,
        "resource":"status-set", "cardinality":"collection", "commands":{
            "list":{"mutates":false,"output":output}
        }, "$defs":defs})
}
impl Group {
    pub(crate) async fn run(self, client: &Client<CompanyScoped>) -> Result<Value, CliError> {
        match self.command {
            Command::List => to_value(client.statuses().list_sets().await?),
        }
    }
}
#[cfg(test)]
mod tests;
