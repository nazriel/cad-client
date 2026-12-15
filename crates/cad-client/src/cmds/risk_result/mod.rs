//! Inspect calculated risk results.
use crate::{
    cli::help::{self, Example},
    error::CliError,
    output::to_value,
};
use cad_api::{
    Client, CompanyScoped,
    domains::risks::RiskUnitResult,
    ids::{ReportingPeriodId, RiskUnitId},
};
use clap::{Args, Subcommand};
use schemars::schema_for;
use serde_json::{Value, json};
#[derive(Debug, Args)]
#[command(arg_required_else_help = true)]
pub struct Group {
    #[command(subcommand)]
    command: Command,
}
const LIST: &[Example] = &[Example::new(
    "cad-cli --output json risk-result list --reporting-period-id 00000000-0000-0000-0000-000000000001 --risk-unit-id 00000000-0000-0000-0000-000000000002",
    "List results for a reporting period and risk unit",
)];
#[derive(Debug, Subcommand)]
enum Command {
    /// List calculated results for a reporting period and risk unit.
    #[command(after_help=help::examples(LIST))]
    List {
        /// Reporting period ID.
        #[arg(long)]
        reporting_period_id: ReportingPeriodId,
        /// Risk unit ID.
        #[arg(long)]
        risk_unit_id: RiskUnitId,
    },
}
pub(crate) fn schema() -> Value {
    let mut output = serde_json::to_value(schema_for!(Vec<RiskUnitResult>)).expect("schema");
    let obj = output.as_object_mut().expect("object");
    obj.remove("$schema");
    let defs = obj.remove("$defs").unwrap_or_else(|| json!({}));
    json!({"$schema":"https://json-schema.org/draft/2020-12/schema","schemaVersion":1,"resource":"risk-result","cardinality":"collection","commands":{"list":{"mutates":false,"options":[{"name":"--reporting-period-id","required":true},{"name":"--risk-unit-id","required":true}],"output":output}},"$defs":defs})
}
impl Group {
    pub(crate) async fn run(self, client: &Client<CompanyScoped>) -> Result<Value, CliError> {
        match self.command {
            Command::List {
                reporting_period_id,
                risk_unit_id,
            } => to_value(
                client
                    .risks()
                    .results(reporting_period_id, risk_unit_id)
                    .await?,
            ),
        }
    }
}
#[cfg(test)]
mod tests;
