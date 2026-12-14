//! Manage system themes.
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
    domains::settings::{SystemTheme, SystemThemeInput},
    ids::SystemThemeId,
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
    "cad-cli --output json system-theme list",
    "List system themes",
)];
const UPDATE: &[Example] = &[Example::new(
    "cad-cli --output json system-theme update 00000000-0000-0000-0000-000000000001 --input theme.json",
    "Replace a system theme",
)];
#[derive(Debug, Subcommand)]
enum Command {
    /// List system themes.
    #[command(after_help=help::examples(LIST))]
    List,
    /// Replace a system theme from JSON --input <file|->.
    #[command(after_help=help::examples(UPDATE))]
    Update(IdInputArgs<SystemThemeId>),
}
pub(crate) fn schema() -> Value {
    let mut defs = Map::new();
    let mut extract = |s: schemars::Schema| {
        let mut v = serde_json::to_value(s).expect("schema");
        let obj = v.as_object_mut().expect("object");
        obj.remove("$schema");
        if let Some(Value::Object(items)) = obj.remove("$defs") {
            for (name, item) in items {
                if let Some(old) = defs.insert(name, item.clone()) {
                    assert_eq!(old, item);
                }
            }
        }
        v
    };
    let list = extract(schema_for!(Vec<SystemTheme>));
    let item = extract(schema_for!(SystemTheme));
    let input = extract(schema_for!(SystemThemeInput));
    json!({"$schema":"https://json-schema.org/draft/2020-12/schema","schemaVersion":1,"resource":"system-theme","cardinality":"collection","commands":{"list":{"mutates":false,"output":list},"update":{"mutates":true,"idArgument":"<id>","input":input,"inputTransport":{"argument":"--input","accepts":["file","stdin"]},"output":item}},"$defs":defs,"serverManagedFields":["id","invertLogoColors"],"example":{"primaryColor":"#000000","textColor":"#ffffff","isLogoOnly":false,"contactEmail":"","supportUrl":"","faviconUrl":"","logo":null}})
}
impl Group {
    pub(crate) async fn run(
        self,
        ctx: &CommandContext<'_>,
        client: &Client<CompanyScoped>,
    ) -> Result<Value, CliError> {
        match self.command {
            Command::List => to_value(client.settings().list_system_themes().await?),
            Command::Update(a) => {
                let x: SystemThemeInput = ctx.read_json(&a.input.input)?;
                to_value(client.settings().update_system_theme(a.id, &x).await?)
            }
        }
    }
}
#[cfg(test)]
mod tests;
