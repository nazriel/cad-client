mod list;

use clap::{Args, Subcommand};

use cad_api::domains::inventory_lines::{
    EmissionDetails, EntityStatus, InventoryBulkPatch, InventoryLine, InventoryLineCounts,
    InventoryLineCreate, InventoryLineIds, InventoryLinePatch, InventoryPage,
    InventoryStatusResult, InventoryStatusUpdate, LifecycleCache,
};
use cad_api::ids::InventoryLineId;
use schemars::schema_for;
use serde_json::{Map, Value, json};

use cad_api::{Client, CompanyScoped, domains::DeleteResult};

use crate::cli::args::{IdArgs, IdInputArgs, InputArgs};
use crate::cli::help::{self, Example};
use crate::error::CliError;
use crate::output::to_value;

#[derive(Debug, Args)]
#[command(arg_required_else_help = true)]
pub struct Group {
    #[command(subcommand)]
    pub(crate) command: Command,
}

const LIST_EXAMPLES: &[Example] = &[
    Example::new(
        "cad-cli inventory-line list",
        "List the first 100 inventory lines",
    ),
    Example::new(
        "cad-cli inventory-line list --page 2 --limit 250",
        "Fetch the second page of 250 lines",
    ),
    Example::new(
        "cad-cli inventory-line list --filter country_inList=PL,DE --sort date_desc",
        "Keep lines from Poland or Germany, newest first",
    ),
];

const GET_EXAMPLES: &[Example] = &[Example::new(
    "cad-cli inventory-line get 00000000-0000-0000-0000-000000000001",
    "Show one inventory line",
)];

const CREATE_EXAMPLES: &[Example] = &[Example::new(
    "cad-cli inventory-line create --input line.json",
    "Create an inventory line from a file",
)];

const PATCH_EXAMPLES: &[Example] = &[Example::new(
    "cad-cli inventory-line patch 00000000-0000-0000-0000-000000000001 --input changes.json",
    "Change only the fields present in the file",
)];

const DELETE_EXAMPLES: &[Example] = &[
    Example::new(
        "cad-cli inventory-line delete 00000000-0000-0000-0000-000000000001",
        "Delete an inventory line after a confirmation prompt",
    ),
    Example::new(
        "cad-cli inventory-line delete 00000000-0000-0000-0000-000000000001 --yes",
        "Delete without prompting, e.g. from a script",
    ),
];

const REACTIVATE: &[Example] = &[Example::new(
    "cad-cli --output json inventory-line reactivate 00000000-0000-0000-0000-000000000001",
    "Reactivate an inventory line",
)];
const DUPLICATE: &[Example] = &[Example::new(
    "cad-cli --output json inventory-line duplicate 00000000-0000-0000-0000-000000000001",
    "Duplicate an inventory line",
)];
const REMOVE_STATUS: &[Example] = &[Example::new(
    "cad-cli --output json inventory-line remove-status 00000000-0000-0000-0000-000000000001",
    "Remove status code 2",
)];
const BULK_PATCH: &[Example] = &[Example::new(
    "cad-cli --output json inventory-line patch-batch --input patches.json",
    "Patch inventory lines",
)];
const SET_STATUS: &[Example] = &[Example::new(
    "cad-cli --output json inventory-line set-status --input status.json --yes",
    "Change selected inventory-line statuses",
)];
const EMISSIONS: &[Example] = &[Example::new(
    "cad-cli --output json inventory-line emission-details 00000000-0000-0000-0000-000000000001",
    "Read emission details",
)];
const LIFECYCLE: &[Example] = &[Example::new(
    "cad-cli --output json inventory-line lifecycle-cache 00000000-0000-0000-0000-000000000001",
    "Read the lifecycle cache",
)];
const COUNTS: &[Example] = &[Example::new(
    "cad-cli --output json inventory-line counts --input ids.json",
    "Count attachments and comments",
)];

#[derive(Debug, Subcommand)]
pub(crate) enum Command {
    /// List inventory lines using dynamic filters and sorting.
    #[command(after_help = help::examples(LIST_EXAMPLES))]
    List(list::Options),
    /// Get one inventory line.
    #[command(after_help = help::examples(GET_EXAMPLES))]
    Get(IdArgs<InventoryLineId>),
    /// Create an inventory line from JSON input.
    #[command(after_help = help::examples(CREATE_EXAMPLES))]
    Create(InputArgs),
    /// Partially update an inventory line from JSON input.
    #[command(after_help = help::examples(PATCH_EXAMPLES))]
    Patch(IdInputArgs<InventoryLineId>),
    /// Reactivate a soft-deleted inventory line.
    #[command(after_help=help::examples(REACTIVATE))]
    Reactivate(IdArgs<InventoryLineId>),
    /// Duplicate an inventory line.
    #[command(after_help=help::examples(DUPLICATE))]
    Duplicate(IdArgs<InventoryLineId>),
    /// Remove status code 2 from an inventory line.
    #[command(after_help=help::examples(REMOVE_STATUS))]
    RemoveStatus(IdArgs<InventoryLineId>),
    /// Apply a batch of patches from JSON --input <file|->.
    #[command(after_help=help::examples(BULK_PATCH))]
    PatchBatch(InputArgs),
    /// Change selected inventory-line statuses from JSON --input <file|->; deletion requires confirmation.
    #[command(after_help=help::examples(SET_STATUS))]
    SetStatus(InputArgs),
    /// Read calculated emission details.
    #[command(after_help=help::examples(EMISSIONS))]
    EmissionDetails(IdArgs<InventoryLineId>),
    /// Read the life-cycle cache.
    #[command(after_help=help::examples(LIFECYCLE))]
    LifecycleCache(IdArgs<InventoryLineId>),
    /// Count attachments and comments for IDs from JSON --input <file|->.
    #[command(after_help=help::examples(COUNTS))]
    Counts(InputArgs),
    /// Delete an inventory line.
    #[command(after_help = help::examples(DELETE_EXAMPLES))]
    Delete(IdArgs<InventoryLineId>),
}

impl Group {
    pub(crate) async fn run(
        self,
        context: &crate::app::context::CommandContext<'_>,
        client: &Client<CompanyScoped>,
    ) -> Result<serde_json::Value, CliError> {
        let inventory_lines = client.inventory_lines();
        match self.command {
            Command::List(options) => {
                let params = options.into_params()?;
                to_value(inventory_lines.list(&params).await?)
            }
            Command::Get(args) => to_value(inventory_lines.get(args.id).await?),
            Command::Create(args) => {
                let input: InventoryLineCreate = context.read_json(&args.input)?;
                to_value(inventory_lines.create(&input).await?)
            }
            Command::Patch(args) => {
                let input: InventoryLinePatch = context.read_json(&args.input.input)?;
                to_value(inventory_lines.patch(args.id, &input).await?)
            }
            Command::Reactivate(a) => to_value(inventory_lines.reactivate(a.id).await?),
            Command::Duplicate(a) => to_value(inventory_lines.duplicate(a.id).await?),
            Command::RemoveStatus(a) => to_value(inventory_lines.remove_status(a.id).await?),
            Command::PatchBatch(a) => {
                let x: InventoryBulkPatch = context.read_json(&a.input)?;
                to_value(inventory_lines.patch_batch(&x).await?)
            }
            Command::SetStatus(a) => {
                let x: InventoryStatusUpdate = context.read_json(&a.input)?;
                if x.status == EntityStatus::Deleted {
                    context.confirm("Mark selected inventory lines deleted?")?;
                }
                to_value(inventory_lines.update_status(&x).await?)
            }
            Command::EmissionDetails(a) => to_value(inventory_lines.emission_details(a.id).await?),
            Command::LifecycleCache(a) => to_value(inventory_lines.lifecycle_cache(a.id).await?),
            Command::Counts(a) => {
                let x: InventoryLineIds = context.read_json(&a.input)?;
                to_value(inventory_lines.counts(&x).await?)
            }
            Command::Delete(args) => {
                context.confirm("Delete this inventory line?")?;
                to_value(inventory_lines.delete(args.id).await?)
            }
        }
    }
}

/// Offline inventory-line command contract.
pub(crate) fn schema() -> Value {
    let mut defs = Map::new();
    let mut extract = |s: schemars::Schema| {
        let mut v = serde_json::to_value(s).expect("schema");
        let obj = v.as_object_mut().expect("object");
        obj.remove("$schema");
        if let Some(Value::Object(items)) = obj.remove("$defs") {
            for (name, item) in items {
                if let Some(old) = defs.insert(name, item.clone()) {
                    assert_eq!(old, item, "conflicting schema definition");
                }
            }
        }
        v
    };
    let item = extract(schema_for!(InventoryLine));
    let page = extract(schema_for!(InventoryPage));
    let create = extract(schema_for!(InventoryLineCreate));
    let patch = extract(schema_for!(InventoryLinePatch));
    let bulk = extract(schema_for!(InventoryBulkPatch));
    let batch_out = extract(schema_for!(Vec<InventoryLine>));
    let status = extract(schema_for!(InventoryStatusUpdate));
    let status_out = extract(schema_for!(InventoryStatusResult));
    let emission = extract(schema_for!(EmissionDetails));
    let lifecycle = extract(schema_for!(LifecycleCache));
    let ids = extract(schema_for!(InventoryLineIds));
    let counts = extract(schema_for!(Vec<InventoryLineCounts>));
    let deletion = extract(schema_for!(DeleteResult<String>));
    json!({"$schema":"https://json-schema.org/draft/2020-12/schema","schemaVersion":1,"resource":"inventory-line","cardinality":"collection","commands":{"list":{"mutates":false,"options":[{"name":"--page","minimum":1,"default":1},{"name":"--limit","minimum":1,"maximum":250,"default":100},{"name":"--filter","repeatable":true},{"name":"--sort","repeatable":true}],"output":page},"get":{"mutates":false,"idArgument":"<id>","output":item},"create":{"mutates":true,"input":create,"inputTransport":{"argument":"--input","accepts":["file","stdin"]},"output":item},"patch":{"mutates":true,"idArgument":"<id>","input":patch,"inputTransport":{"argument":"--input","accepts":["file","stdin"]},"output":item},"delete":{"mutates":true,"idArgument":"<id>","confirmationRequired":true,"output":deletion},"reactivate":{"mutates":true,"idArgument":"<id>","output":item},"duplicate":{"mutates":true,"idArgument":"<id>","output":item},"remove-status":{"mutates":true,"idArgument":"<id>","statusCode":2,"output":item},"patch-batch":{"mutates":true,"input":bulk,"inputTransport":{"argument":"--input","accepts":["file","stdin"]},"output":batch_out},"set-status":{"mutates":true,"confirmationRequiredWhen":"status is DELETED","input":status,"inputTransport":{"argument":"--input","accepts":["file","stdin"]},"output":status_out},"emission-details":{"mutates":false,"idArgument":"<id>","output":emission},"lifecycle-cache":{"mutates":false,"idArgument":"<id>","output":lifecycle},"counts":{"mutates":false,"input":ids,"inputTransport":{"argument":"--input","accepts":["file","stdin"]},"output":counts}},"$defs":defs,"serverManagedFields":["id"],"example":{"measurementIds":["00000000-0000-0000-0000-000000000001"]}})
}
#[cfg(test)]
mod tests;
