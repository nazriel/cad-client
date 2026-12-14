//! Manage risk units.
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
    domains::risks::{RiskUnit, RiskUnitInput, RiskUnitStatsPage, RiskUnitsPage},
    ids::RiskUnitId,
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
    "cad-cli --output json risk-unit list",
    "List risk units",
)];
const STATS: &[Example] = &[Example::new(
    "cad-cli --output json risk-unit stats",
    "List risk-unit statistics",
)];
const CREATE: &[Example] = &[Example::new(
    "cad-cli --output json risk-unit create --input risk.json",
    "Create a risk unit",
)];
const UPDATE: &[Example] = &[Example::new(
    "cad-cli --output json risk-unit update 00000000-0000-0000-0000-000000000001 --input risk.json",
    "Replace a risk unit",
)];
const DUPLICATE: &[Example] = &[Example::new(
    "cad-cli --output json risk-unit duplicate 00000000-0000-0000-0000-000000000001",
    "Duplicate a risk unit",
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
    /// List a page of risk units.
    #[command(after_help=help::examples(LIST))]
    List(PageArgs),
    /// List a page of risk-unit statistics.
    #[command(after_help=help::examples(STATS))]
    Stats(PageArgs),
    /// Create a risk unit from JSON --input <file|->.
    #[command(after_help=help::examples(CREATE))]
    Create(InputArgs),
    /// Replace a risk unit from JSON --input <file|->.
    #[command(after_help=help::examples(UPDATE))]
    Update(IdInputArgs<RiskUnitId>),
    /// Duplicate a risk unit.
    #[command(after_help=help::examples(DUPLICATE))]
    Duplicate(IdArgs<RiskUnitId>),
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
    let page = extract(schema_for!(RiskUnitsPage));
    let statistics = extract(schema_for!(RiskUnitStatsPage));
    let input = extract(schema_for!(RiskUnitInput));
    let item = extract(schema_for!(RiskUnit));
    json!({"$schema":"https://json-schema.org/draft/2020-12/schema","schemaVersion":1,"resource":"risk-unit","cardinality":"collection","commands":{"list":{"mutates":false,"options":[{"name":"--page","minimum":1,"default":1},{"name":"--limit","minimum":1,"maximum":250,"default":25},{"name":"--order","type":"string"}],"output":page},"stats":{"mutates":false,"options":[{"name":"--page","minimum":1,"default":1},{"name":"--limit","minimum":1,"maximum":250,"default":25},{"name":"--order","type":"string"}],"output":statistics},"create":{"mutates":true,"input":input,"inputTransport":{"argument":"--input","accepts":["file","stdin"]},"output":item},"update":{"mutates":true,"idArgument":"<id>","input":input,"inputTransport":{"argument":"--input","accepts":["file","stdin"]},"output":item},"duplicate":{"mutates":true,"idArgument":"<id>","output":item}},"$defs":defs,"serverManagedFields":["id"],"example":{"label":"Office","description":"","organizationalUnitId":"00000000-0000-0000-0000-000000000001","locationSource":"Brussels","revenueCurrencyId":"00000000-0000-0000-0000-000000000002","revenueValue":null}})
}
impl Group {
    pub(crate) async fn run(
        self,
        ctx: &CommandContext<'_>,
        client: &Client<CompanyScoped>,
    ) -> Result<Value, CliError> {
        let risks = client.risks();
        match self.command {
            Command::List(a) => to_value(risks.list(a.page, a.limit, a.order.as_deref()).await?),
            Command::Stats(a) => to_value(risks.stats(a.page, a.limit, a.order.as_deref()).await?),
            Command::Create(a) => {
                let x: RiskUnitInput = ctx.read_json(&a.input)?;
                to_value(risks.create(&x).await?)
            }
            Command::Update(a) => {
                let x: RiskUnitInput = ctx.read_json(&a.input.input)?;
                to_value(risks.update(a.id, &x).await?)
            }
            Command::Duplicate(a) => to_value(risks.duplicate(a.id).await?),
        }
    }
}
#[cfg(test)]
mod tests;
