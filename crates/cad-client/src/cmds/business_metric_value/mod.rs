//! Commands for business metric values.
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
    domains::{
        DeleteResult,
        business_metrics::{BusinessMetricValue, BusinessMetricValueInput},
    },
    ids::BusinessMetricValueId,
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
    "cad-cli --output json business-metric-value list",
    "List business metric values",
)];
const GET: &[Example] = &[Example::new(
    "cad-cli --output json business-metric-value get 00000000-0000-0000-0000-000000000001",
    "Get one resource",
)];
const CREATE: &[Example] = &[Example::new(
    "cad-cli --output json business-metric-value create --input input.json",
    "Create a resource from JSON",
)];
const UPDATE: &[Example] = &[Example::new(
    "cad-cli --output json business-metric-value update 00000000-0000-0000-0000-000000000001 --input input.json",
    "Update a resource from JSON",
)];
const DELETE: &[Example] = &[Example::new(
    "cad-cli business-metric-value delete 00000000-0000-0000-0000-000000000001 --yes",
    "Delete without prompting",
)];
const DUPLICATE: &[Example] = &[Example::new(
    "cad-cli --output json business-metric-value duplicate 00000000-0000-0000-0000-000000000001",
    "Duplicate a metric value",
)];
const STATUS: &[Example] = &[Example::new(
    "cad-cli --output json business-metric-value set-status 00000000-0000-0000-0000-000000000001 active",
    "Change metric value status",
)];
#[derive(Debug, clap::ValueEnum, Clone, Copy)]
enum Status {
    Draft,
    Active,
    Deleted,
}
impl From<Status> for cad_api::domains::business_metrics::MetricValueStatus {
    fn from(value: Status) -> Self {
        match value {
            Status::Draft => Self::Draft,
            Status::Active => Self::Active,
            Status::Deleted => Self::Deleted,
        }
    }
}
#[derive(Debug, Args)]
struct StatusArgs {
    /// Metric value ID.
    id: BusinessMetricValueId,
    /// New status.
    status: Status,
}
#[derive(Debug, Args)]
struct ListArgs {
    /// One-based page.
    #[arg(long,default_value_t=1,value_parser=clap::value_parser!(u64).range(1..))]
    page: u64,
    /// Page size, at most 250.
    #[arg(long,default_value_t=25,value_parser=clap::value_parser!(u64).range(1..=250))]
    limit: u64,
    /// Platform-native ordering expression.
    #[arg(long)]
    order: Option<String>,
}
#[derive(Debug, Subcommand)]
enum Command {
    /// List business metric values.
    #[command(after_help=help::examples(LIST))]
    List(ListArgs),
    /// Get one resource.
    #[command(after_help=help::examples(GET))]
    Get(IdArgs<BusinessMetricValueId>),
    /// Create from JSON --input <file|->.
    #[command(after_help=help::examples(CREATE))]
    Create(InputArgs),
    /// Update from ID-free JSON --input <file|->.
    #[command(after_help=help::examples(UPDATE))]
    Update(IdInputArgs<BusinessMetricValueId>),
    /// Delete after confirmation.
    #[command(after_help=help::examples(DELETE))]
    Delete(IdArgs<BusinessMetricValueId>),
    /// Duplicate a metric value.
    #[command(after_help=help::examples(DUPLICATE))]
    Duplicate(IdArgs<BusinessMetricValueId>),
    /// Change a metric value status; deleted requires confirmation.
    #[command(after_help=help::examples(STATUS))]
    SetStatus(StatusArgs),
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
    let list = output(schema_for!(
        cad_api::domains::business_metrics::BusinessMetricValuesPage
    ));
    let item = output(schema_for!(BusinessMetricValue));
    let input = output(schema_for!(BusinessMetricValueInput));
    let deleted = output(schema_for!(DeleteResult<BusinessMetricValueId>));
    let mut commands = json!({"list":{"mutates":false,"output":list},"get":{"mutates":false,"idArgument":"<id>","output":item},"create":{"mutates":true,"input":input,"inputTransport":{"argument":"--input","accepts":["file","stdin"]},"output":item},"update":{"mutates":true,"idArgument":"<id>","input":input,"inputTransport":{"argument":"--input","accepts":["file","stdin"]},"output":item},"delete":{"mutates":true,"idArgument":"<id>","confirmationRequired":true,"output":deleted}});
    commands["list"]["options"] = json!([{"name":"--page","minimum":1,"default":1},{"name":"--limit","minimum":1,"maximum":250,"default":25},{"name":"--order","type":"string"}]);
    commands["duplicate"] = json!({"mutates":true,"idArgument":"<id>","output":item});
    commands["set-status"] = json!({"mutates":true,"idArgument":"<id>","statusValues":["draft","active","deleted"],"confirmationFor":["deleted"],"output":item});
    json!({"$schema":"https://json-schema.org/draft/2020-12/schema","schemaVersion":1,"resource":"business-metric-value","cardinality":"collection","commands":commands,"$defs":defs,"serverManagedFields":["id"],"example":{"startDate":"2026-01-01","endDate":"2026-12-31","showAsRange":true,"dateGranularity":"YEAR","businessMetricId":null,"reportingPeriodId":"00000000-0000-0000-0000-000000000001","organizationalUnitId":"00000000-0000-0000-0000-000000000002","value":1.0,"description":"Total"}})
}
impl Group {
    pub(crate) async fn run(
        self,
        context: &CommandContext<'_>,
        client: &Client<CompanyScoped>,
    ) -> Result<Value, CliError> {
        let handle = client.business_metric_values();
        match self.command {
            Command::List(args) => to_value(
                handle
                    .list(args.page, args.limit, args.order.as_deref())
                    .await?,
            ),
            Command::Get(args) => to_value(handle.get(args.id).await?),
            Command::Create(args) => {
                let input: BusinessMetricValueInput = context.read_json(&args.input)?;
                to_value(handle.create(&input).await?)
            }
            Command::Update(args) => {
                let input: BusinessMetricValueInput = context.read_json(&args.input.input)?;
                to_value(handle.update(args.id, &input).await?)
            }
            Command::Delete(args) => {
                context.confirm("Delete this resource?")?;
                to_value(handle.delete(args.id).await?)
            }
            Command::Duplicate(args) => to_value(handle.duplicate(args.id).await?),
            Command::SetStatus(args) => {
                if matches!(args.status, Status::Deleted) {
                    context.confirm("Mark this metric value deleted?")?;
                }
                to_value(handle.set_status(args.id, args.status.into()).await?)
            }
        }
    }
}
#[cfg(test)]
mod tests;
