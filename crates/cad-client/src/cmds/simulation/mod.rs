//! Simulation commands.
use crate::{
    app::context::CommandContext,
    cli::{
        args::{IdArgs, IdInputArgs},
        help::{self, Example},
    },
    error::CliError,
    output::to_value,
};
use cad_api::{
    Client, CompanyScoped,
    domains::{
        DeleteResult,
        simulations::{Simulation, SimulationInput, SimulationResults, SimulationStatus},
    },
    ids::SimulationId,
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
    "cad-cli --output json simulation list",
    "List simulations",
)];
const GET: &[Example] = &[Example::new(
    "cad-cli --output json simulation get 00000000-0000-0000-0000-000000000001",
    "Get a simulation",
)];
const UPDATE: &[Example] = &[Example::new(
    "cad-cli --output json simulation update 00000000-0000-0000-0000-000000000001 --input simulation.json",
    "Update a simulation",
)];
const DELETE: &[Example] = &[Example::new(
    "cad-cli simulation delete 00000000-0000-0000-0000-000000000001 --yes",
    "Delete a simulation without prompting",
)];
const STATUS: &[Example] = &[Example::new(
    "cad-cli --output json simulation status 00000000-0000-0000-0000-000000000001",
    "Inspect a calculation",
)];
const RESULTS: &[Example] = &[Example::new(
    "cad-cli --output json simulation results 00000000-0000-0000-0000-000000000001 --page 1 --limit 100",
    "Read a page of results",
)];
const CALCULATE: &[Example] = &[Example::new(
    "cad-cli --output json simulation calculate 00000000-0000-0000-0000-000000000001",
    "Start a calculation",
)];
#[derive(Debug, Args)]
struct ResultArgs {
    /// Simulation ID.
    id: SimulationId,
    /// One-based page number.
    #[arg(long, default_value_t=1, value_parser=clap::value_parser!(u64).range(1..))]
    page: u64,
    /// Page size, at most 1000.
    #[arg(long, default_value_t=1000, value_parser=clap::value_parser!(u64).range(1..=1000))]
    limit: u64,
}
#[derive(Debug, Subcommand)]
enum Command {
    /// List simulations.
    #[command(after_help=help::examples(LIST))]
    List,
    /// Get a simulation by ID.
    #[command(after_help=help::examples(GET))]
    Get(IdArgs<SimulationId>),
    /// Update a simulation from ID-free JSON.
    #[command(after_help=help::examples(UPDATE))]
    Update(IdInputArgs<SimulationId>),
    /// Delete a simulation after confirmation.
    #[command(after_help=help::examples(DELETE))]
    Delete(IdArgs<SimulationId>),
    /// Inspect calculation status.
    #[command(after_help=help::examples(STATUS))]
    Status(IdArgs<SimulationId>),
    /// Read a page of simulation results.
    #[command(after_help=help::examples(RESULTS))]
    Results(ResultArgs),
    /// Start a simulation calculation.
    #[command(after_help=help::examples(CALCULATE))]
    Calculate(IdArgs<SimulationId>),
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
    let list = output(schema_for!(Vec<Simulation>));
    let item = output(schema_for!(Simulation));
    let input = output(schema_for!(SimulationInput));
    let deleted = output(schema_for!(DeleteResult<SimulationId>));
    let status = output(schema_for!(SimulationStatus));
    let results = output(schema_for!(SimulationResults));
    json!({"$schema":"https://json-schema.org/draft/2020-12/schema","schemaVersion":1,"resource":"simulation","cardinality":"collection","commands":{
        "list":{"mutates":false,"output":list},"get":{"mutates":false,"idArgument":"<id>","output":item},
        "update":{"mutates":true,"idArgument":"<id>","input":input,"inputTransport":{"argument":"--input","accepts":["file","stdin"]},"output":item},
        "delete":{"mutates":true,"idArgument":"<id>","confirmationRequired":true,"output":deleted},
        "status":{"mutates":false,"idArgument":"<id>","output":status},
        "results":{"mutates":false,"idArgument":"<id>","options":[{"name":"--page","minimum":1,"default":1},{"name":"--limit","minimum":1,"maximum":1000,"default":1000}],"output":results},
        "calculate":{"mutates":true,"idArgument":"<id>","output":{}}
    },"$defs":defs,"serverManagedFields":["id"],"example":{"description":"Plan","reportingPeriodId":"00000000-0000-0000-0000-000000000001","startYear":2025,"endYear":2030,"position":0}})
}
impl Group {
    pub(crate) async fn run(
        self,
        context: &CommandContext<'_>,
        client: &Client<CompanyScoped>,
    ) -> Result<Value, CliError> {
        let simulations = client.simulations();
        match self.command {
            Command::List => to_value(simulations.list().await?),
            Command::Get(args) => to_value(simulations.get(args.id).await?),
            Command::Update(args) => {
                let input: SimulationInput = context.read_json(&args.input.input)?;
                to_value(simulations.update(args.id, &input).await?)
            }
            Command::Delete(args) => {
                context.confirm("Delete this simulation?")?;
                to_value(simulations.delete(args.id).await?)
            }
            Command::Status(args) => to_value(simulations.status(args.id).await?),
            Command::Results(args) => {
                to_value(simulations.results(args.id, args.page, args.limit).await?)
            }
            Command::Calculate(args) => to_value(simulations.calculate(args.id).await?),
        }
    }
}
#[cfg(test)]
mod tests;
