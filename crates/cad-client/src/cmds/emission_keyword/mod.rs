//! List emission factor emission-keyword values.
use crate::{
    cli::help::{self, Example},
    error::CliError,
    output::to_value,
};
use cad_api::{Client, CompanyScoped, domains::emission_factors::Keyword, ids::ActivityCategoryId};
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
    "cad-cli --output json emission-keyword list --activity-category-id 7428a57b-ec02-4cf4-90fe-b8d4df7a234e",
    "List available values",
)];
#[derive(Debug, Subcommand)]
enum Command {
    /// List available values for an activity category.
    #[command(after_help = help::examples(EXAMPLES))]
    List {
        #[arg(long)]
        activity_category_id: ActivityCategoryId,
    },
}
pub(crate) fn schema() -> Value {
    let mut output = serde_json::to_value(schema_for!(Vec<Keyword>)).expect("serializable schema");
    let obj = output.as_object_mut().expect("object schema");
    obj.remove("$schema");
    let defs = obj.remove("$defs").unwrap_or_else(|| json!({}));
    json!({"$schema":"https://json-schema.org/draft/2020-12/schema","schemaVersion":1,"resource":"emission-keyword","cardinality":"collection","commands":{"list":{"mutates":false,"options":[{"name":"--activity-category-id","type":"string","required":true}],"output":output}},"$defs":defs})
}
impl Group {
    pub(crate) async fn run(self, client: &Client<CompanyScoped>) -> Result<Value, CliError> {
        match self.command {
            Command::List {
                activity_category_id,
            } => to_value(
                client
                    .emission_factors()
                    .keywords(activity_category_id)
                    .await?,
            ),
        }
    }
}
#[cfg(test)]
mod tests;
