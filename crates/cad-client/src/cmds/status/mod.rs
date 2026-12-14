//! Company status, group, and set commands.
mod tree;
use crate::{
    cli::help::{self, Example},
    error::CliError,
    output::to_value,
};
use cad_api::{
    Client, CompanyScoped,
    domains::statuses::{Status, StatusGroup, StatusSet},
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
const LIST_EXAMPLES: &[Example] = &[Example::new(
    "cad-cli --output json status list",
    "List company statuses as JSON",
)];
const GROUP_EXAMPLES: &[Example] = &[Example::new(
    "cad-cli --output json status list-groups",
    "List company status groups as JSON",
)];
const SET_EXAMPLES: &[Example] = &[Example::new(
    "cad-cli --output json status list-sets",
    "List company status sets as JSON",
)];
const TREE_EXAMPLES: &[Example] = &[
    Example::new("cad-cli status tree", "Show the resolved status hierarchy"),
    Example::new(
        "cad-cli --output json status tree",
        "Print the hierarchy as JSON",
    ),
];
#[derive(Debug, Subcommand)]
pub(crate) enum Command {
    /// Resolve status sets, groups and statuses into a hierarchy.
    #[command(after_help = help::examples(TREE_EXAMPLES))]
    Tree,
    /// List the company's statuses.
    #[command(after_help = help::examples(LIST_EXAMPLES))]
    List,
    /// List the company's status groups.
    #[command(after_help = help::examples(GROUP_EXAMPLES))]
    ListGroups,
    /// List the company's status sets.
    #[command(after_help = help::examples(SET_EXAMPLES))]
    ListSets,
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
    let statuses = output(schema_for!(Vec<Status>));
    let groups = output(schema_for!(Vec<StatusGroup>));
    let sets = output(schema_for!(Vec<StatusSet>));
    let tree = output(schema_for!(tree::StatusTree));
    json!({"$schema":"https://json-schema.org/draft/2020-12/schema", "schemaVersion":1,
        "resource":"status", "cardinality":"collection", "commands": {
            "tree": {"mutates":false,"output":tree},
            "list": {"mutates":false,"output":statuses},
            "list-groups": {"mutates":false,"output":groups},
            "list-sets": {"mutates":false,"output":sets}
        }, "$defs":defs})
}
impl Group {
    pub(crate) async fn run(self, client: &Client<CompanyScoped>) -> Result<Value, CliError> {
        let statuses = client.statuses();
        match self.command {
            Command::Tree => {
                let (sets, groups, entries) = tokio::try_join!(
                    statuses.list_sets(),
                    statuses.list_groups(),
                    statuses.list()
                )?;
                to_value(tree::StatusTree::build(sets, groups, entries)?)
            }
            Command::List => to_value(statuses.list().await?),
            Command::ListGroups => to_value(statuses.list_groups().await?),
            Command::ListSets => to_value(statuses.list_sets().await?),
        }
    }
}
#[cfg(test)]
mod tests;

pub(crate) use tree::table_rows as tree_table_rows;
