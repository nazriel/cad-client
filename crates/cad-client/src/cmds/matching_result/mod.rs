//! Bulk-matching result workflows.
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
    domains::bulk_matching::{
        MatchingResultPage, MatchingResultResponse, MatchingResultsStatusUpdate,
        MatchingResultsUpdate, MatchingResultsUpdateResponse, ResultStatus,
    },
    ids::{MatchingRequestId, MatchingResultId},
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
    "cad-cli --output json matching-result list 00000000-0000-0000-0000-000000000001",
    "List results for a request",
)];
const GET: &[Example] = &[Example::new(
    "cad-cli --output json matching-result get 00000000-0000-0000-0000-000000000001",
    "Read a result",
)];
const PATCH: &[Example] = &[Example::new(
    "cad-cli --output json matching-result patch --input changes.json",
    "Update results",
)];
const STATUS: &[Example] = &[Example::new(
    "cad-cli --output json matching-result set-status --input status.json --yes",
    "Set result status",
)];
#[derive(Debug, Args)]
struct ListOptions {
    id: MatchingRequestId,
    #[arg(long,default_value_t=1,value_parser=clap::value_parser!(u32).range(1..))]
    page: u32,
    #[arg(long,default_value_t=25,value_parser=clap::value_parser!(u32).range(1..=250))]
    limit: u32,
    #[arg(long)]
    order: Option<String>,
}
#[derive(Debug, Subcommand)]
enum Command {
    /// List results for a matching request.
    #[command(after_help=help::examples(LIST))]
    List(ListOptions),
    /// Get a result by ID.
    #[command(after_help=help::examples(GET))]
    Get(IdArgs<MatchingResultId>),
    /// Patch selected results from JSON input.
    #[command(after_help=help::examples(PATCH))]
    Patch(InputArgs),
    /// Set selected result status from JSON input; deletion requires confirmation.
    #[command(after_help=help::examples(STATUS))]
    SetStatus(InputArgs),
}
pub(crate) fn schema() -> Value {
    let mut defs = Map::new();
    let mut add = |schema: schemars::Schema| {
        let mut v = serde_json::to_value(schema).expect("schema");
        let obj = v.as_object_mut().unwrap();
        obj.remove("$schema");
        if let Some(Value::Object(x)) = obj.remove("$defs") {
            for (k, v) in x {
                if let Some(prev) = defs.insert(k, v.clone()) {
                    assert_eq!(prev, v);
                }
            }
        }
        v
    };
    let list = add(schema_for!(MatchingResultPage));
    let item = add(schema_for!(MatchingResultResponse));
    let patch = add(schema_for!(MatchingResultsUpdate));
    let status = add(schema_for!(MatchingResultsStatusUpdate));
    let output = add(schema_for!(MatchingResultsUpdateResponse));
    let items = add(schema_for!(Vec<MatchingResultResponse>));
    json!({"$schema":"https://json-schema.org/draft/2020-12/schema","schemaVersion":1,"resource":"matching-result","cardinality":"collection","commands":{
      "list":{"mutates":false,"idArguments":["<matching-request-id>"],"options":[{"name":"--page","minimum":1,"default":1},{"name":"--limit","minimum":1,"maximum":250,"default":25},{"name":"--order"}],"output":list},
      "get":{"mutates":false,"idArguments":["<id>"],"output":item},
      "patch":{"mutates":true,"input":patch,"inputTransport":{"argument":"--input","accepts":["file","stdin"]},"output":items},
      "set-status":{"mutates":true,"confirmationRequiredWhen":"status is DELETED","input":status,"inputTransport":{"argument":"--input","accepts":["file","stdin"]},"output":output}},"$defs":defs})
}
impl Group {
    pub(crate) async fn run(
        self,
        ctx: &CommandContext<'_>,
        client: &Client<CompanyScoped>,
    ) -> Result<Value, CliError> {
        let api = client.bulk_matching();
        match self.command {
            Command::List(a) => to_value(
                api.list_results(a.id, a.page, a.limit, a.order.as_deref())
                    .await?,
            ),
            Command::Get(a) => to_value(api.get_result(a.id).await?),
            Command::Patch(a) => {
                let x: MatchingResultsUpdate = ctx.read_json(&a.input)?;
                to_value(api.update_results(&x).await?)
            }
            Command::SetStatus(a) => {
                let x: MatchingResultsStatusUpdate = ctx.read_json(&a.input)?;
                if x.status == ResultStatus::Deleted {
                    ctx.confirm("Delete the selected matching results?")?;
                }
                to_value(api.set_result_status(&x).await?)
            }
        }
    }
}
#[cfg(test)]
mod tests;
