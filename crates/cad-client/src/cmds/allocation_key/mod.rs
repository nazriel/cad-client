//! Manage product-footprint resources.
use crate::{
    app::context::CommandContext,
    cli::{
        args::{IdArgs, IdInputArgs, InputArgs},
        help::{self, Example},
    },
    error::CliError,
    output::to_value,
};
use cad_api::{
    Client, CompanyScoped,
    domains::product_footprints::{
        AllocationKey, AllocationKeyCreate, AllocationKeyStatsPage, AllocationKeyUpdate,
        AllocationKeysPage, EntityStatus, StatusInput, StatusResult,
    },
    ids::AllocationKeyId,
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
    "cad-cli --output json allocation-key list",
    "List resources",
)];
const EXAMPLE_STATS: &[Example] = &[Example::new(
    "cad-cli --output json allocation-key stats",
    "List statistics",
)];
const EXAMPLE_CREATE: &[Example] = &[Example::new(
    "cad-cli --output json allocation-key create --input item.json",
    "Create a resource",
)];
const EXAMPLE_UPDATE: &[Example] = &[Example::new(
    "cad-cli --output json allocation-key update 00000000-0000-0000-0000-000000000001 --input item.json",
    "Replace a resource",
)];
const DUPLICATE: &[Example] = &[Example::new(
    "cad-cli --output json allocation-key duplicate 00000000-0000-0000-0000-000000000001",
    "Duplicate a resource",
)];
const STATUS: &[Example] = &[Example::new(
    "cad-cli --output json allocation-key set-status 00000000-0000-0000-0000-000000000001 --input status.json",
    "Set the status",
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
    /// List a page.
    #[command(after_help=help::examples(LIST))]
    List(PageArgs),
    /// List a page of statistics.
    #[command(after_help=help::examples(EXAMPLE_STATS))]
    Stats(PageArgs),
    /// Create from JSON input.
    #[command(after_help=help::examples(EXAMPLE_CREATE))]
    Create(InputArgs),
    /// Replace from JSON input.
    #[command(after_help=help::examples(EXAMPLE_UPDATE))]
    Update(IdInputArgs<AllocationKeyId>),
    /// Duplicate a resource.
    #[command(after_help=help::examples(DUPLICATE))]
    Duplicate(IdArgs<AllocationKeyId>),
    /// Set lifecycle status from JSON input; deletion requires confirmation.
    #[command(after_help=help::examples(STATUS))]
    SetStatus(IdInputArgs<AllocationKeyId>),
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
    let page = extract(schema_for!(AllocationKeysPage));
    let statistics_page = extract(schema_for!(AllocationKeyStatsPage));
    let create = extract(schema_for!(AllocationKeyCreate));
    let update = extract(schema_for!(AllocationKeyUpdate));
    let item = extract(schema_for!(AllocationKey));
    let status = extract(schema_for!(StatusInput));
    let response = extract(schema_for!(StatusResult<String>));
    json!({"$schema":"https://json-schema.org/draft/2020-12/schema","schemaVersion":1,"resource":"allocation-key","cardinality":"collection","commands":{"list":{"mutates":false,"options":[{"name":"--page","minimum":1,"default":1},{"name":"--limit","minimum":1,"maximum":250,"default":25},{"name":"--order","type":"string"}],"output":page},"stats":{"mutates":false,"options":[{"name":"--page","minimum":1,"default":1},{"name":"--limit","minimum":1,"maximum":250,"default":25},{"name":"--order","type":"string"}],"output":statistics_page},"create":{"mutates":true,"input":create,"inputTransport":{"argument":"--input","accepts":["file","stdin"]},"output":item},"update":{"mutates":true,"idArgument":"<id>","input":update,"inputTransport":{"argument":"--input","accepts":["file","stdin"]},"output":item},"duplicate":{"mutates":true,"idArgument":"<id>","output":item},"set-status":{"mutates":true,"confirmationRequiredWhen":"status is DELETED","idArgument":"<id>","input":status,"inputTransport":{"argument":"--input","accepts":["file","stdin"]},"output":response}},"$defs":defs,"example":{"label":"Example","description":""}})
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
                h.allocation_keys(a.page, a.limit, a.order.as_deref())
                    .await?,
            ),
            Command::Stats(a) => to_value(
                h.allocation_key_stats(a.page, a.limit, a.order.as_deref())
                    .await?,
            ),
            Command::Create(a) => {
                let x: AllocationKeyCreate = ctx.read_json(&a.input)?;
                to_value(h.create_allocation_key(&x).await?)
            }
            Command::Update(a) => {
                let x: AllocationKeyUpdate = ctx.read_json(&a.input.input)?;
                to_value(h.update_allocation_key(a.id, &x).await?)
            }
            Command::Duplicate(a) => to_value(h.duplicate_allocation_key(a.id).await?),
            Command::SetStatus(a) => {
                let x: StatusInput = ctx.read_json(&a.input.input)?;
                if x.status == EntityStatus::Deleted {
                    ctx.confirm("Mark this resource deleted?")?;
                }
                to_value(h.allocation_key_status(a.id, x.status).await?)
            }
        }
    }
}
#[cfg(test)]
mod tests;
