//! Read emission-factor publication records.
use crate::{
    cli::help::{self, Example},
    error::CliError,
    output::to_value,
};
use cad_api::ids::DatasetVersionId;
use cad_api::{Client, CompanyScoped, domains::emission_factors::Publication};
use clap::{Args, Subcommand};
use schemars::schema_for;
use serde_json::{Value, json};

#[derive(Debug, Args)]
#[command(arg_required_else_help = true)]
pub struct Group {
    #[command(subcommand)]
    command: Command,
}
const EXAMPLES: &[Example] = &[
    Example::new(
        "cad-cli --output json publication list",
        "List publication records",
    ),
    Example::new(
        "cad-cli publication list --dataset-version-id 00000000-0000-0000-0000-000000000001",
        "Filter publications by dataset version",
    ),
];
#[derive(Debug, Subcommand)]
enum Command {
    /// List available publication records.
    #[command(after_help = help::examples(EXAMPLES))]
    List {
        #[arg(long)]
        dataset_version_id: Option<DatasetVersionId>,
    },
}
pub(crate) fn schema() -> Value {
    let mut output =
        serde_json::to_value(schema_for!(Vec<Publication>)).expect("serializable schema");
    let obj = output.as_object_mut().expect("object schema");
    obj.remove("$schema");
    let defs = obj.remove("$defs").unwrap_or_else(|| json!({}));
    json!({"$schema":"https://json-schema.org/draft/2020-12/schema", "schemaVersion":1, "resource":"publication", "cardinality":"collection", "commands":{"list":{"mutates":false, "options": [{"name":"--dataset-version-id","type":"string","required":false}], "output":output}}, "$defs":defs})
}
impl Group {
    pub(crate) async fn run(self, client: &Client<CompanyScoped>) -> Result<Value, CliError> {
        match self.command {
            Command::List { dataset_version_id } => to_value(
                client
                    .emission_factors()
                    .publications(dataset_version_id)
                    .await?,
            ),
        }
    }
}
#[cfg(test)]
mod tests;
