//! List emission factor dataset-version records.
use crate::{
    cli::help::{self, Example},
    error::CliError,
    output::to_value,
};
use cad_api::{Client, CompanyScoped, domains::emission_factors::DatasetVersion};
use clap::{Args, Subcommand};
use schemars::schema_for;
use serde_json::{Value, json};
#[derive(Debug, Args)]
#[command(arg_required_else_help = true)]
pub struct Group {
    #[command(subcommand)]
    command: Command,
}
const EXAMPLES: &[Example] = &[Example::new(
    "cad-cli --output json dataset-version list",
    "List dataset-version records",
)];
#[derive(Debug, Subcommand)]
enum Command {
    /// List available dataset-version records.
    #[command(after_help = help::examples(EXAMPLES))]
    List,
}
pub(crate) fn schema() -> Value {
    let mut output =
        serde_json::to_value(schema_for!(Vec<DatasetVersion>)).expect("serializable schema");
    let obj = output.as_object_mut().expect("object schema");
    obj.remove("$schema");
    let defs = obj.remove("$defs").unwrap_or_else(|| json!({}));
    json!({"$schema":"https://json-schema.org/draft/2020-12/schema","schemaVersion":1,"resource":"dataset-version","cardinality":"collection","commands":{"list":{"mutates":false,"output":output}},"$defs":defs})
}
impl Group {
    pub(crate) async fn run(self, client: &Client<CompanyScoped>) -> Result<Value, CliError> {
        match self.command {
            Command::List => to_value(client.emission_factors().dataset_versions().await?),
        }
    }
}
#[cfg(test)]
mod tests;
