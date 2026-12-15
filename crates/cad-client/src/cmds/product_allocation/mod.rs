//! Inventory-line product allocations.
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
    domains::product_footprints::{
        InventoryAllocation, InventoryAllocationInput, InventoryAllocationPatch,
    },
    ids::InventoryLineId,
};
use clap::{Args, Subcommand};
use schemars::schema_for;
use serde_json::{Map, Value, json};
use std::collections::BTreeMap;
#[derive(Debug, Args)]
#[command(arg_required_else_help = true)]
pub struct Group {
    #[command(subcommand)]
    command: Command,
}
const LIST: &[Example] = &[Example::new(
    "cad-cli --output json product-allocation list",
    "List inventory-line allocations",
)];
const REPLACE: &[Example] = &[Example::new(
    "cad-cli --output json product-allocation replace 00000000-0000-0000-0000-000000000001 --input allocation.json",
    "Replace an allocation",
)];
const PATCH: &[Example] = &[Example::new(
    "cad-cli --output json product-allocation patch 00000000-0000-0000-0000-000000000001 --input patch.json",
    "Partially update an allocation",
)];
#[derive(Debug, Args)]
struct PageArgs {
    /// One-based page.
    #[arg(long,default_value_t=1,value_parser=clap::value_parser!(u64).range(1..))]
    page: u64,
    /// Page size, at most 250.
    #[arg(long,default_value_t=25,value_parser=clap::value_parser!(u64).range(1..=250))]
    limit: u64,
    /// Platform ordering.
    #[arg(long)]
    order: Option<String>,
}
#[derive(Debug, Subcommand)]
enum Command {
    /// List inventory-line allocations.
    #[command(after_help=help::examples(LIST))]
    List(PageArgs),
    /// Replace an allocation from JSON input.
    #[command(after_help=help::examples(REPLACE))]
    Replace(IdInputArgs<InventoryLineId>),
    /// Partially update an allocation from JSON input.
    #[command(after_help=help::examples(PATCH))]
    Patch(IdInputArgs<InventoryLineId>),
}
pub(crate) fn schema() -> Value {
    let mut defs = Map::new();
    let mut extract = |s: schemars::Schema| {
        let mut v = serde_json::to_value(s).expect("schema");
        let o = v.as_object_mut().expect("object");
        o.remove("$schema");
        if let Some(Value::Object(d)) = o.remove("$defs") {
            for (k, v) in d {
                if let Some(old) = defs.insert(k, v.clone()) {
                    assert_eq!(old, v);
                }
            }
        }
        v
    };
    let list = extract(schema_for!(BTreeMap<String,InventoryAllocation>));
    let item = extract(schema_for!(InventoryAllocation));
    let input = extract(schema_for!(InventoryAllocationInput));
    let patch = extract(schema_for!(InventoryAllocationPatch));
    json!({"$schema":"https://json-schema.org/draft/2020-12/schema","schemaVersion":1,"resource":"product-allocation","cardinality":"collection","commands":{"list":{"mutates":false,"options":[{"name":"--page","minimum":1,"default":1},{"name":"--limit","minimum":1,"maximum":250,"default":25},{"name":"--order","type":"string"}],"output":list},"replace":{"mutates":true,"idArgument":"<id>","input":input,"inputTransport":{"argument":"--input","accepts":["file","stdin"]},"output":item},"patch":{"mutates":true,"idArgument":"<id>","input":patch,"inputTransport":{"argument":"--input","accepts":["file","stdin"]},"output":item}},"$defs":defs,"example":{"lifecycleStage":"PRODUCTION","allocationKeyId":null}})
}
impl Group {
    pub(crate) async fn run(
        self,
        ctx: &CommandContext<'_>,
        client: &Client<CompanyScoped>,
    ) -> Result<Value, CliError> {
        let h = client.product_footprints();
        match self.command {
            Command::List(a) => to_value(
                h.inventory_allocations(a.page, a.limit, a.order.as_deref())
                    .await?,
            ),
            Command::Replace(a) => {
                let x: InventoryAllocationInput = ctx.read_json(&a.input.input)?;
                to_value(h.replace_inventory_allocation(a.id, &x).await?)
            }
            Command::Patch(a) => {
                let x: InventoryAllocationPatch = ctx.read_json(&a.input.input)?;
                to_value(h.patch_inventory_allocation(a.id, &x).await?)
            }
        }
    }
}
#[cfg(test)]
mod tests;
