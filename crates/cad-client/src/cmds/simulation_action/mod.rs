//! Commands for simulation actions.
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
        simulations::{ActionInput, ActionStatusResult, EntityStatus, SimulationAction},
    },
    ids::{SimulationActionId, SimulationGroupId, SimulationId},
};
use clap::{Args, Subcommand, ValueEnum};
use schemars::schema_for;
use serde_json::{Map, Value, json};
#[derive(Debug, Args)]
#[command(arg_required_else_help = true)]
pub struct Group {
    #[command(subcommand)]
    command: Command,
}
const LIST: &[Example] = &[Example::new(
    "cad-cli --output json simulation-action list",
    "List simulation actions",
)];
const GET: &[Example] = &[Example::new(
    "cad-cli --output json simulation-action get 00000000-0000-0000-0000-000000000001",
    "Get one resource",
)];
const CREATE: &[Example] = &[Example::new(
    "cad-cli --output json simulation-action create --input input.json",
    "Create a resource from JSON",
)];
const UPDATE: &[Example] = &[Example::new(
    "cad-cli --output json simulation-action update 00000000-0000-0000-0000-000000000001 --input input.json",
    "Update a resource from JSON",
)];
const DELETE: &[Example] = &[Example::new(
    "cad-cli simulation-action delete 00000000-0000-0000-0000-000000000001 --yes",
    "Delete without prompting",
)];
const STATUS: &[Example] = &[Example::new(
    "cad-cli --output json simulation-action set-status 00000000-0000-0000-0000-000000000001 active",
    "Change resource status",
)];
const TEMPLATES: &[Example] = &[Example::new(
    "cad-cli --output json simulation-action templates",
    "List action and manipulation templates",
)];
#[derive(Debug, Clone, Copy, ValueEnum)]
enum Status {
    Draft,
    Active,
    Deleted,
}
impl From<Status> for EntityStatus {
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
    /// Resource ID.
    id: SimulationActionId,
    /// New status.
    status: Status,
}
#[derive(Debug, Args)]
struct ListArgs {
    /// Filter by simulation ID.
    #[arg(long)]
    simulation_id: Option<SimulationId>,
    /// Filter by group ID.
    #[arg(long)]
    group_id: Option<SimulationGroupId>,
}
#[derive(Debug, Subcommand)]
enum Command {
    /// List simulation actions with optional server-side filters.
    #[command(after_help=help::examples(LIST))]
    List(ListArgs),
    /// Get one resource.
    #[command(after_help=help::examples(GET))]
    Get(IdArgs<SimulationActionId>),
    /// Create from JSON --input <file|->.
    #[command(after_help=help::examples(CREATE))]
    Create(InputArgs),
    /// Replace from ID-free JSON --input <file|->.
    #[command(after_help=help::examples(UPDATE))]
    Update(IdInputArgs<SimulationActionId>),
    /// Delete after confirmation.
    #[command(after_help=help::examples(DELETE))]
    Delete(IdArgs<SimulationActionId>),
    /// Change resource status; deleted requires confirmation.
    #[command(after_help=help::examples(STATUS))]
    SetStatus(StatusArgs),
    /// List action and manipulation templates.
    #[command(after_help=help::examples(TEMPLATES))]
    Templates,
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
    let list = output(schema_for!(Vec<SimulationAction>));
    let item = output(schema_for!(SimulationAction));
    let input = output(schema_for!(ActionInput));
    let deleted = output(schema_for!(DeleteResult<SimulationActionId>));
    let status = output(schema_for!(ActionStatusResult));
    let templates = output(schema_for!(cad_api::domains::simulations::ActionTemplates));
    let mut commands = json!({"list":{"mutates":false,"filters":["--simulation-id","--group-id"],"output":list},"get":{"mutates":false,"idArgument":"<id>","output":item},"create":{"mutates":true,"input":input,"inputTransport":{"argument":"--input","accepts":["file","stdin"]},"output":item},"update":{"mutates":true,"idArgument":"<id>","input":input,"inputTransport":{"argument":"--input","accepts":["file","stdin"]},"output":item},"delete":{"mutates":true,"idArgument":"<id>","confirmationRequired":true,"output":deleted},"set-status":{"mutates":true,"idArgument":"<id>","statusValues":["draft","active","deleted"],"confirmationFor":["deleted"],"output":status}});
    commands["templates"] = json!({"mutates":false,"output":templates});
    json!({"$schema":"https://json-schema.org/draft/2020-12/schema","schemaVersion":1,"resource":"simulation-action","cardinality":"collection","commands":commands,"$defs":defs,"serverManagedFields":["id"],"example":{"groupId":"00000000-0000-0000-0000-000000000001","description":"Action","isActive":true,"startYear":2025,"endYear":2030,"organizationUnitId":"00000000-0000-0000-0000-000000000002","activityCategoryId":null,"position":0}})
}
impl Group {
    pub(crate) async fn run(
        self,
        context: &CommandContext<'_>,
        client: &Client<CompanyScoped>,
    ) -> Result<Value, CliError> {
        let handle = client.simulation_actions();
        match self.command {
            Command::List(args) => to_value(handle.list(args.simulation_id, args.group_id).await?),
            Command::Get(args) => to_value(handle.get(args.id).await?),
            Command::Create(args) => {
                let input: ActionInput = context.read_json(&args.input)?;
                to_value(handle.create(&input).await?)
            }
            Command::Update(args) => {
                let input: ActionInput = context.read_json(&args.input.input)?;
                to_value(handle.update(args.id, &input).await?)
            }
            Command::Delete(args) => {
                context.confirm("Delete this simulation action?")?;
                to_value(handle.delete(args.id).await?)
            }
            Command::SetStatus(args) => {
                if matches!(args.status, Status::Deleted) {
                    context.confirm("Mark this resource deleted?")?;
                }
                to_value(handle.set_status(args.id, args.status.into()).await?)
            }
            Command::Templates => to_value(handle.templates().await?),
        }
    }
}
#[cfg(test)]
mod tests;
