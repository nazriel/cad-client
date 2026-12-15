//! Commands for business metrics.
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
        business_metrics::{BusinessMetric, BusinessMetricInput},
    },
    ids::BusinessMetricId,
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
    "cad-cli --output json business-metric list",
    "List business metrics",
)];
const GET: &[Example] = &[Example::new(
    "cad-cli --output json business-metric get 00000000-0000-0000-0000-000000000001",
    "Get one resource",
)];
const CREATE: &[Example] = &[Example::new(
    "cad-cli --output json business-metric create --input input.json",
    "Create a resource from JSON",
)];
const UPDATE: &[Example] = &[Example::new(
    "cad-cli --output json business-metric update 00000000-0000-0000-0000-000000000001 --input input.json",
    "Update a resource from JSON",
)];
const DELETE: &[Example] = &[Example::new(
    "cad-cli business-metric delete 00000000-0000-0000-0000-000000000001 --yes",
    "Delete without prompting",
)];

#[derive(Debug, Subcommand)]
enum Command {
    /// List business metrics.
    #[command(after_help=help::examples(LIST))]
    List,
    /// Get one resource.
    #[command(after_help=help::examples(GET))]
    Get(IdArgs<BusinessMetricId>),
    /// Create from JSON --input <file|->.
    #[command(after_help=help::examples(CREATE))]
    Create(InputArgs),
    /// Update from ID-free JSON --input <file|->.
    #[command(after_help=help::examples(UPDATE))]
    Update(IdInputArgs<BusinessMetricId>),
    /// Delete after confirmation.
    #[command(after_help=help::examples(DELETE))]
    Delete(IdArgs<BusinessMetricId>),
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
    let list = output(schema_for!(Vec<BusinessMetric>));
    let item = output(schema_for!(BusinessMetric));
    let input = output(schema_for!(BusinessMetricInput));
    let deleted = output(schema_for!(DeleteResult<BusinessMetricId>));
    let commands = json!({"list":{"mutates":false,"output":list},"get":{"mutates":false,"idArgument":"<id>","output":item},"create":{"mutates":true,"input":input,"inputTransport":{"argument":"--input","accepts":["file","stdin"]},"output":item},"update":{"mutates":true,"idArgument":"<id>","input":input,"inputTransport":{"argument":"--input","accepts":["file","stdin"]},"output":item},"delete":{"mutates":true,"idArgument":"<id>","confirmationRequired":true,"output":deleted}});

    json!({"$schema":"https://json-schema.org/draft/2020-12/schema","schemaVersion":1,"resource":"business-metric","cardinality":"collection","commands":commands,"$defs":defs,"serverManagedFields":["id"],"example":{"name":"Revenue","unitId":null}})
}
impl Group {
    pub(crate) async fn run(
        self,
        context: &CommandContext<'_>,
        client: &Client<CompanyScoped>,
    ) -> Result<Value, CliError> {
        let handle = client.business_metrics();
        match self.command {
            Command::List => to_value(handle.list().await?),
            Command::Get(args) => to_value(handle.get(args.id).await?),
            Command::Create(args) => {
                let input: BusinessMetricInput = context.read_json(&args.input)?;
                to_value(handle.create(&input).await?)
            }
            Command::Update(args) => {
                let input: BusinessMetricInput = context.read_json(&args.input.input)?;
                to_value(handle.update(args.id, &input).await?)
            }
            Command::Delete(args) => {
                context.confirm("Delete this resource?")?;
                to_value(handle.delete(args.id).await?)
            }
        }
    }
}
#[cfg(test)]
mod tests;
