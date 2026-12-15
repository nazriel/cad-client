//! Look up geographic locations.
use crate::{
    cli::help::{self, Example},
    error::CliError,
    output::to_value,
};
use cad_api::{Client, CompanyScoped, domains::locations::LocationData};
use clap::{Args, Subcommand};
use schemars::schema_for;
use serde_json::{Value, json};
#[derive(Debug, Args)]
#[command(arg_required_else_help = true)]
pub struct Group {
    #[command(subcommand)]
    command: Command,
}
const LOOKUP: &[Example] = &[Example::new(
    "cad-cli --output json location lookup 'Brussels, Belgium'",
    "Resolve a location",
)];
#[derive(Debug, Subcommand)]
enum Command {
    /// Resolve a search term to coordinates and a label.
    #[command(after_help = help::examples(LOOKUP))]
    Lookup {
        /// Location or address to search for.
        search_term: String,
    },
}
pub(crate) fn schema() -> Value {
    let mut output = serde_json::to_value(schema_for!(LocationData)).expect("serializable schema");
    let obj = output.as_object_mut().expect("object schema");
    obj.remove("$schema");
    let defs = obj.remove("$defs").unwrap_or_else(|| json!({}));
    json!({"$schema":"https://json-schema.org/draft/2020-12/schema","schemaVersion":1,"resource":"location","cardinality":"lookup","commands":{"lookup":{"mutates":false,"arguments":[{"name":"search-term","type":"string","required":true}],"output":output}},"$defs":defs})
}
impl Group {
    pub(crate) async fn run(self, client: &Client<CompanyScoped>) -> Result<Value, CliError> {
        match self.command {
            Command::Lookup { search_term } => {
                to_value(client.locations().lookup(&search_term).await?)
            }
        }
    }
}
#[cfg(test)]
mod tests;
