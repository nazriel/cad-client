//! List emission factors in a dataset version.
use crate::{
    cli::{
        args::IdArgs,
        help::{self, Example},
    },
    error::CliError,
    output::to_value,
};
use cad_api::{
    Client, CompanyScoped,
    domains::emission_factors::{
        ConnectedFactorPage, EmissionFactor, EmissionFactorValue, FactorPage,
    },
    ids::{DatasetVersionId, EmissionFactorId},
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
const EXAMPLES: &[Example] = &[Example::new(
    "cad-cli --output json emission-factor list --dataset-version-id f99df8c2-81e5-4d6b-8f24-e0d557ebf4d2",
    "List factor summaries",
)];
const SIMILARITY: &[Example] = &[Example::new(
    "cad-cli --output json emission-factor list --dataset-version-id 0083c8b5-eb47-4565-993d-cf596d1ab961 --similarity banana",
    "Find similar factors in a dataset version",
)];
const GET: &[Example] = &[Example::new(
    "cad-cli --output json emission-factor get 00000000-0000-0000-0000-000000000001",
    "Read a factor",
)];
const VALUES: &[Example] = &[Example::new(
    "cad-cli --output json emission-factor values 00000000-0000-0000-0000-000000000001",
    "List a factor's values",
)];
const CONNECTED: &[Example] = &[
    Example::new(
        "cad-cli --output json emission-factor list-connected --page 1 --limit 25",
        "List factors from connected datasets",
    ),
    Example::new(
        "cad-cli --output json emission-factor list-connected --similarity banana",
        "Find similar factors across connected datasets",
    ),
];
#[derive(Debug, Subcommand)]
enum Command {
    /// List factors across connected dataset versions.
    #[command(after_help = help::examples(CONNECTED))]
    ListConnected {
        #[arg(long, default_value_t=1, value_parser=clap::value_parser!(u32).range(1..))]
        page: u32,
        #[arg(long, default_value_t=25, value_parser=clap::value_parser!(u32).range(1..=250))]
        limit: u32,
        #[arg(long)]
        order: Option<String>,
        /// Search by semantic similarity; defaults to `similarity_desc` ordering.
        #[arg(long)]
        similarity: Option<String>,
    },
    /// Get base data for an emission factor.
    #[command(after_help = help::examples(GET))]
    Get(IdArgs<EmissionFactorId>),
    /// List values for a factor, optionally selecting a dataset version.
    #[command(after_help = help::examples(VALUES))]
    Values {
        id: EmissionFactorId,
        #[arg(long)]
        dataset_version_id: Option<DatasetVersionId>,
    },
    /// List factor summaries; --similarity uses the deprecated v1 search endpoint.
    #[command(after_help = help::examples(&[EXAMPLES, SIMILARITY].concat()))]
    List {
        #[arg(long)]
        dataset_version_id: DatasetVersionId,
        /// Rank results by similarity to this search text (uses deprecated v1).
        #[arg(long)]
        similarity: Option<String>,
        #[arg(long, default_value_t = 1, value_parser = clap::value_parser!(u32).range(1..))]
        page: u32,
        #[arg(long, default_value_t = 25, value_parser = clap::value_parser!(u32).range(1..=250))]
        limit: u32,
    },
}
pub(crate) fn schema() -> Value {
    let mut defs = Map::new();
    let mut add = |schema: schemars::Schema| {
        let mut value = serde_json::to_value(schema).expect("schema");
        let obj = value.as_object_mut().expect("object");
        obj.remove("$schema");
        if let Some(Value::Object(items)) = obj.remove("$defs") {
            for (name, def) in items {
                if let Some(old) = defs.insert(name, def.clone()) {
                    assert_eq!(old, def);
                }
            }
        }
        value
    };
    let page = add(schema_for!(FactorPage));
    let item = add(schema_for!(EmissionFactor));
    let values = add(schema_for!(Vec<EmissionFactorValue>));
    let connected = add(schema_for!(ConnectedFactorPage));
    json!({"$schema":"https://json-schema.org/draft/2020-12/schema","schemaVersion":1,"resource":"emission-factor","cardinality":"collection","commands":{"list-connected":{"mutates":false,"options":[{"name":"--page","minimum":1,"default":1},{"name":"--limit","minimum":1,"maximum":250,"default":25},{"name":"--order"},{"name":"--similarity","type":"string"}],"output":connected},"list":{"mutates":false,"options":[{"name":"--dataset-version-id","type":"string","required":true},{"name":"--similarity","type":"string","required":false,"description":"Uses deprecated v1 endpoint"},{"name":"--page","minimum":1,"default":1},{"name":"--limit","minimum":1,"maximum":250,"default":25}],"output":page},"get":{"mutates":false,"idArguments":["<id>"],"output":item},"values":{"mutates":false,"idArguments":["<id>"],"options":[{"name":"--dataset-version-id","type":"string","required":false}],"output":values}},"$defs":defs})
}
impl Group {
    pub(crate) async fn run(self, client: &Client<CompanyScoped>) -> Result<Value, CliError> {
        match self.command {
            Command::ListConnected {
                page,
                limit,
                order,
                similarity,
            } => {
                let api = client.emission_factors();
                let result = if let Some(search) = similarity {
                    api.search_connected_factors(&search, page, limit, order.as_deref())
                        .await?
                } else {
                    api.connected_factors(page, limit, order.as_deref()).await?
                };
                to_value(result)
            }
            Command::Get(args) => to_value(client.emission_factors().get(args.id).await?),
            Command::Values {
                id,
                dataset_version_id,
            } => to_value(
                client
                    .emission_factors()
                    .values(id, dataset_version_id)
                    .await?,
            ),
            Command::List {
                dataset_version_id,
                similarity,
                page,
                limit,
            } => {
                let api = client.emission_factors();
                let result = if let Some(search) = similarity {
                    api.search_similar(dataset_version_id, &search, page, limit)
                        .await?
                } else {
                    api.factors(dataset_version_id, page, limit).await?
                };
                to_value(result)
            }
        }
    }
}
#[cfg(test)]
mod tests;
