//! Commands for report themes.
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
    domains::reports::{ReportTheme, ReportThemeInput},
    ids::ReportThemeId,
};
use clap::{Args, Subcommand};
use schemars::schema_for;
use serde_json::{Map, Value, json};
#[derive(Debug, Args)]
#[command(arg_required_else_help = true)]
pub struct Group {
    #[command(subcommand)]
    command: Command,
}
const LIST: &[Example] = &[Example::new(
    "cad-cli --output json report-theme list",
    "List report themes",
)];
const UPDATE: &[Example] = &[Example::new(
    "cad-cli --output json report-theme update 00000000-0000-0000-0000-000000000001 --input input.json",
    "Update from JSON",
)];
#[derive(Debug, Subcommand)]
enum Command {
    /// List report themes.
    #[command(after_help=help::examples(LIST))]
    List,

    /// Update from ID-free JSON --input <file|->.
    #[command(after_help=help::examples(UPDATE))]
    Update(IdInputArgs<ReportThemeId>),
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
    let list = output(schema_for!(Vec<ReportTheme>));
    let item = output(schema_for!(ReportTheme));
    let input = output(schema_for!(ReportThemeInput));
    let commands = json!({"list":{"mutates":false,"output":list},"update":{"mutates":true,"idArgument":"<id>","input":input,"inputTransport":{"argument":"--input","accepts":["file","stdin"]},"output":item}});

    json!({"$schema":"https://json-schema.org/draft/2020-12/schema","schemaVersion":1,"resource":"report-theme","cardinality":"collection","commands":commands,"$defs":defs,"serverManagedFields":["id"],"example":{"backgroundColor":"#ffffff","hasFrontCover":true,"hasBackCover":false,"title":"Report","image":null}})
}
impl Group {
    pub(crate) async fn run(
        self,
        context: &CommandContext<'_>,
        client: &Client<CompanyScoped>,
    ) -> Result<Value, CliError> {
        let catalog = client.report_catalog();
        match self.command {
            Command::List => to_value(catalog.themes().await?),

            Command::Update(args) => {
                let input: ReportThemeInput = context.read_json(&args.input.input)?;
                to_value(catalog.update_theme(args.id, &input).await?)
            }
        }
    }
}
#[cfg(test)]
mod tests;
