//! List emission factors in a dataset version.
use crate::{
    cli::help::{self, Example},
    error::CliError,
    output::to_value,
};
use cad_api::{
    Client, CompanyScoped, domains::emission_factors::FactorPage, ids::DatasetVersionId,
};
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
    "cad-cli --output json emission-factor list --dataset-version-id f99df8c2-81e5-4d6b-8f24-e0d557ebf4d2",
    "List factor summaries",
)];
#[derive(Debug, Subcommand)]
enum Command {
    /// List a page of factor summaries in a dataset version.
    #[command(after_help = help::examples(EXAMPLES))]
    List {
        #[arg(long)]
        dataset_version_id: DatasetVersionId,
        #[arg(long, default_value_t = 1, value_parser = clap::value_parser!(u32).range(1..))]
        page: u32,
        #[arg(long, default_value_t = 25, value_parser = clap::value_parser!(u32).range(1..=250))]
        limit: u32,
    },
}
pub(crate) fn schema() -> Value {
    let mut output = serde_json::to_value(schema_for!(FactorPage)).expect("serializable schema");
    let obj = output.as_object_mut().expect("object schema");
    obj.remove("$schema");
    let defs = obj.remove("$defs").unwrap_or_else(|| json!({}));
    json!({"$schema":"https://json-schema.org/draft/2020-12/schema","schemaVersion":1,"resource":"emission-factor","cardinality":"collection","commands":{"list":{"mutates":false,"options":[{"name":"--dataset-version-id","type":"string","required":true},{"name":"--page","minimum":1,"default":1},{"name":"--limit","minimum":1,"maximum":250,"default":25}],"output":output}},"$defs":defs})
}
impl Group {
    pub(crate) async fn run(self, client: &Client<CompanyScoped>) -> Result<Value, CliError> {
        match self.command {
            Command::List {
                dataset_version_id,
                page,
                limit,
            } => to_value(
                client
                    .emission_factors()
                    .factors(dataset_version_id, page, limit)
                    .await?,
            ),
        }
    }
}
#[cfg(test)]
mod tests;
