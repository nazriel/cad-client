//! List units available for emission factor selection.
use crate::{
    cli::help::{self, Example},
    error::CliError,
    output::to_value,
};
use cad_api::{
    Client, CompanyScoped,
    domains::units::Unit,
    ids::{ActivityCategoryId, DatasetVersionId},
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
    "cad-cli --output json emission-unit list --activity-category-id 7428a57b-ec02-4cf4-90fe-b8d4df7a234e",
    "List matching units",
)];
#[derive(Debug, Subcommand)]
enum Command {
    /// List units for an activity category and optional factor selection.
    #[command(after_help=help::examples(EXAMPLES))]
    List {
        #[arg(long)]
        activity_category_id: ActivityCategoryId,
        #[arg(long)]
        keyword: Option<String>,
        #[arg(long)]
        attribute: Option<String>,
        #[arg(long)]
        dataset_version_id: Option<DatasetVersionId>,
    },
}
pub(crate) fn schema() -> Value {
    let mut output = serde_json::to_value(schema_for!(Vec<Unit>)).expect("schema");
    let obj = output.as_object_mut().expect("object");
    obj.remove("$schema");
    let defs = obj.remove("$defs").unwrap_or_else(|| json!({}));
    json!({"$schema":"https://json-schema.org/draft/2020-12/schema","schemaVersion":1,"resource":"emission-unit","cardinality":"collection","commands":{"list":{"mutates":false,"options":[{"name":"--activity-category-id","required":true},{"name":"--keyword"},{"name":"--attribute"},{"name":"--dataset-version-id"}],"output":output}},"$defs":defs})
}
impl Group {
    pub(crate) async fn run(self, client: &Client<CompanyScoped>) -> Result<Value, CliError> {
        match self.command {
            Command::List {
                activity_category_id,
                keyword,
                attribute,
                dataset_version_id,
            } => to_value(
                client
                    .emission_factors()
                    .units(
                        activity_category_id,
                        keyword.as_deref(),
                        attribute.as_deref(),
                        dataset_version_id,
                    )
                    .await?,
            ),
        }
    }
}
#[cfg(test)]
mod tests;
