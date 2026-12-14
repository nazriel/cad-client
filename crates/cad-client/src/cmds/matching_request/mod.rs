//! Bulk-matching request workflows.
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
    domains::bulk_matching::{
        MatchingRequestCreate, MatchingRequestPage, MatchingRequestResponse,
        MatchingRequestTrackingResponse, MatchingRequestUpdate,
    },
    ids::MatchingRequestId,
};
use clap::{Args, Subcommand};
use schemars::schema_for;
use serde_json::{Map, Value, json};
use std::{io::Write, path::PathBuf};
#[derive(Debug, Args)]
#[command(arg_required_else_help = true)]
pub struct Group {
    #[command(subcommand)]
    command: Command,
}
const LIST: &[Example] = &[Example::new(
    "cad-cli --output json matching-request list",
    "List matching requests",
)];
const CREATE: &[Example] = &[Example::new(
    "cad-cli --output json matching-request create --input request.json",
    "Create a matching request",
)];
const GET: &[Example] = &[Example::new(
    "cad-cli --output json matching-request get 00000000-0000-0000-0000-000000000001",
    "Read a matching request",
)];
const PATCH: &[Example] = &[Example::new(
    "cad-cli --output json matching-request patch 00000000-0000-0000-0000-000000000001 --input changes.json",
    "Update a matching request",
)];
const TRACK: &[Example] = &[Example::new(
    "cad-cli --output json matching-request tracking 00000000-0000-0000-0000-000000000001",
    "Read matching progress",
)];
const INSPECT: &[Example] = &[Example::new(
    "cad-cli --output json matching-request inspect 00000000-0000-0000-0000-000000000001",
    "Inspect a matching request",
)];
const START: &[Example] = &[Example::new(
    "cad-cli --output json matching-request start 00000000-0000-0000-0000-000000000001",
    "Start matching",
)];
const EXPORT: &[Example] = &[Example::new(
    "cad-cli --output json matching-request export 00000000-0000-0000-0000-000000000001 --out results.xlsx",
    "Download a matching export",
)];
#[derive(Debug, Args)]
struct ListOptions {
    #[arg(long,default_value_t=1,value_parser=clap::value_parser!(u32).range(1..))]
    page: u32,
    #[arg(long,default_value_t=25,value_parser=clap::value_parser!(u32).range(1..=250))]
    limit: u32,
    #[arg(long)]
    order: Option<String>,
}
#[derive(Debug, Args)]
struct Export {
    id: MatchingRequestId,
    #[arg(long)]
    out: PathBuf,
    #[arg(long)]
    force: bool,
}
#[derive(Debug, Subcommand)]
enum Command {
    /// List matching requests.
    #[command(after_help=help::examples(LIST))]
    List(ListOptions),
    /// Create a matching request from JSON input.
    #[command(after_help=help::examples(CREATE))]
    Create(InputArgs),
    /// Get a matching request by ID.
    #[command(after_help=help::examples(GET))]
    Get(IdArgs<MatchingRequestId>),
    /// Patch a matching request using JSON input.
    #[command(after_help=help::examples(PATCH))]
    Patch(IdInputArgs<MatchingRequestId>),
    /// Get matching progress.
    #[command(after_help=help::examples(TRACK))]
    Tracking(IdArgs<MatchingRequestId>),
    /// Inspect the source file for a request.
    #[command(after_help=help::examples(INSPECT))]
    Inspect(IdArgs<MatchingRequestId>),
    /// Start matching a request.
    #[command(after_help=help::examples(START))]
    Start(IdArgs<MatchingRequestId>),
    /// Download the matching result spreadsheet to a file.
    #[command(after_help=help::examples(EXPORT))]
    Export(Export),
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
    let create = add(schema_for!(MatchingRequestCreate));
    let patch = add(schema_for!(MatchingRequestUpdate));
    let item = add(schema_for!(MatchingRequestResponse));
    let list = add(schema_for!(MatchingRequestPage));
    let tracking = add(schema_for!(MatchingRequestTrackingResponse));
    json!({"$schema":"https://json-schema.org/draft/2020-12/schema","schemaVersion":1,"resource":"matching-request","cardinality":"collection","commands":{
      "list":{"mutates":false,"options":[{"name":"--page","minimum":1,"default":1},{"name":"--limit","minimum":1,"maximum":250,"default":25},{"name":"--order"}],"output":list},
      "create":{"mutates":true,"input":create,"inputTransport":{"argument":"--input","accepts":["file","stdin"]},"output":item},
      "get":{"mutates":false,"idArguments":["<id>"],"output":item},
      "patch":{"mutates":true,"idArguments":["<id>"],"input":patch,"inputTransport":{"argument":"--input","accepts":["file","stdin"]},"output":item},
      "tracking":{"mutates":false,"idArguments":["<id>"],"output":tracking},
      "inspect":{"mutates":true,"idArguments":["<id>"],"output":item},
      "start":{"mutates":true,"idArguments":["<id>"],"output":item},
      "export":{"mutates":false,"idArguments":["<id>"],"options":[{"name":"--out","required":true},{"name":"--force","required":false}],"outputFile":true}},"$defs":defs})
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
                api.list_requests(a.page, a.limit, a.order.as_deref())
                    .await?,
            ),
            Command::Create(a) => {
                let x: MatchingRequestCreate = ctx.read_json(&a.input)?;
                to_value(api.create_request(&x).await?)
            }
            Command::Get(a) => to_value(api.get_request(a.id).await?),
            Command::Patch(a) => {
                let x: MatchingRequestUpdate = ctx.read_json(&a.input.input)?;
                to_value(api.update_request(a.id, &x).await?)
            }
            Command::Tracking(a) => to_value(api.tracking(a.id).await?),
            Command::Inspect(a) => to_value(api.inspect(a.id).await?),
            Command::Start(a) => to_value(api.start(a.id).await?),
            Command::Export(a) => {
                let bytes = api.export(a.id).await?;
                let parent = a
                    .out
                    .parent()
                    .filter(|p| !p.as_os_str().is_empty())
                    .unwrap_or_else(|| std::path::Path::new("."));
                let mut file = tempfile::NamedTempFile::new_in(parent)?;
                file.write_all(&bytes)?;
                if a.force {
                    file.persist(&a.out).map_err(|e| CliError::Io(e.error))?;
                } else {
                    file.persist_noclobber(&a.out)
                        .map_err(|e| CliError::Io(e.error))?;
                }
                Ok(json!({"id":a.id,"path":a.out}))
            }
        }
    }
}
#[cfg(test)]
mod tests;
