//! Import sheet-mapping commands.
use crate::{
    app::context::CommandContext,
    cli::{
        args::{IdArgs, InputArgs},
        help::{self, Example},
    },
    error::CliError,
    output::to_value,
};
use cad_api::{
    Client, CompanyScoped,
    domains::imports::{SheetMapping, SheetRangeInput},
    ids::{ImportId, ImportSheetMappingId},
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
    "cad-cli --output json import-sheet-mapping list 00000000-0000-0000-0000-000000000001",
    "List an import's sheets",
)];
const ACTIVATE: &[Example] = &[Example::new(
    "cad-cli --output json import-sheet-mapping activate 00000000-0000-0000-0000-000000000001 00000000-0000-0000-0000-000000000002",
    "Activate a sheet",
)];
const UPDATE: &[Example] = &[Example::new(
    "cad-cli --output json import-sheet-mapping update 00000000-0000-0000-0000-000000000001 00000000-0000-0000-0000-000000000002 --input range.json",
    "Update a sheet range",
)];
#[derive(Debug, Args)]
struct SheetArgs {
    /// Parent import ID.
    import_id: ImportId,
    /// Sheet mapping ID.
    sheet_id: ImportSheetMappingId,
}
#[derive(Debug, Args)]
struct UpdateArgs {
    #[command(flatten)]
    sheet: SheetArgs,
    #[command(flatten)]
    input: InputArgs,
}
#[derive(Debug, Subcommand)]
enum Command {
    /// List sheet mappings of an import.
    #[command(after_help=help::examples(LIST))]
    List(IdArgs<ImportId>),
    /// Activate a sheet mapping.
    #[command(after_help=help::examples(ACTIVATE))]
    Activate(SheetArgs),
    /// Update a sheet range from JSON --input <file|->.
    #[command(after_help=help::examples(UPDATE))]
    Update(UpdateArgs),
}
pub(crate) fn schema() -> Value {
    let mut defs = Map::new();
    let mut output = |schema: schemars::Schema| {
        let mut value = serde_json::to_value(schema).expect("schema");
        let obj = value.as_object_mut().expect("object");
        obj.remove("$schema");
        if let Some(Value::Object(items)) = obj.remove("$defs") {
            for (name, def) in items {
                if let Some(old) = defs.insert(name.clone(), def.clone()) {
                    assert_eq!(old, def, "conflicting schema definition {name}");
                }
            }
        }
        value
    };
    let list = output(schema_for!(Vec<SheetMapping>));
    let item = output(schema_for!(SheetMapping));
    let input = output(schema_for!(SheetRangeInput));
    json!({"$schema":"https://json-schema.org/draft/2020-12/schema","schemaVersion":1,"resource":"import-sheet-mapping","cardinality":"collection","commands":{"list":{"idArguments":["<import-id>"],"mutates":false,"output":list},"activate":{"idArguments":["<import-id>","<sheet-id>"],"mutates":true,"output":item},"update":{"idArguments":["<import-id>","<sheet-id>"],"mutates":true,"input":input,"inputTransport":{"argument":"--input","accepts":["file","stdin"]},"output":item}},"$defs":defs,"example":{"range":"A1:D20"}})
}
impl Group {
    pub(crate) async fn run(
        self,
        context: &CommandContext<'_>,
        client: &Client<CompanyScoped>,
    ) -> Result<Value, CliError> {
        let sheets = client.import_sheets();
        match self.command {
            Command::List(args) => to_value(sheets.list(args.id).await?),
            Command::Activate(args) => {
                to_value(sheets.activate(args.import_id, args.sheet_id).await?)
            }
            Command::Update(args) => {
                let input: SheetRangeInput = context.read_json(&args.input.input)?;
                to_value(
                    sheets
                        .update_range(args.sheet.import_id, args.sheet.sheet_id, &input)
                        .await?,
                )
            }
        }
    }
}
#[cfg(test)]
mod tests;
