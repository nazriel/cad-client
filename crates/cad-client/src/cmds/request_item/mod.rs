//! Manage company data request items.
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
        requests::{
            AttachmentCommentCount, AutogenerateInput, BatchStatusInput, BatchStatusResult,
            CountInput, RequestItem, RequestItemInput, RequestPage, RequestStatusCount,
            StatusInput, TemplateDocumentInput,
        },
    },
    ids::{ReportingPeriodId, RequestItemId},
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
const ID: &str = "00000000-0000-0000-0000-000000000001";
const LIST: &[Example] = &[Example::new(
    "cad-cli request-item list --page 1 --limit 25",
    "List one page of request items",
)];
const GET: &[Example] = &[Example::new(
    "cad-cli request-item get 00000000-0000-0000-0000-000000000001",
    "Read a request item",
)];
const CREATE: &[Example] = &[Example::new(
    "cad-cli request-item create --input request.json",
    "Create a request item",
)];
const UPDATE: &[Example] = &[Example::new(
    "cad-cli request-item update 00000000-0000-0000-0000-000000000001 --input request.json",
    "Replace a request item",
)];
const DELETE: &[Example] = &[Example::new(
    "cad-cli request-item delete 00000000-0000-0000-0000-000000000001",
    "Delete a request item after confirmation",
)];
const PREVIEW: &[Example] = &[Example::new(
    "cad-cli --output json request-item email-preview 00000000-0000-0000-0000-000000000001",
    "Read an email preview",
)];
const SEND: &[Example] = &[Example::new(
    "cad-cli request-item send-emails 00000000-0000-0000-0000-000000000001",
    "Send request emails after confirmation",
)];
const SET_STATUS: &[Example] = &[Example::new(
    "cad-cli request-item set-status 00000000-0000-0000-0000-000000000001 --input status.json",
    "Change a request's entity status",
)];
const TEMPLATE: &[Example] = &[Example::new(
    "cad-cli request-item set-template 00000000-0000-0000-0000-000000000001 --input template.json",
    "Change a request's template document",
)];
const COUNTS: &[Example] = &[Example::new(
    "cad-cli request-item counts --input ids.json",
    "Count attachments and comments",
)];
const AUTO: &[Example] = &[Example::new(
    "cad-cli request-item autogenerate --input generation.json",
    "Generate request items after confirmation",
)];
const BATCH: &[Example] = &[Example::new(
    "cad-cli request-item set-status-batch --input status-batch.json",
    "Change selected requests' entity status",
)];
const STATUS_COUNTS: &[Example] = &[Example::new(
    "cad-cli request-item status-counts --reporting-period-id 00000000-0000-0000-0000-000000000001",
    "Count request workflow statuses",
)];
#[derive(Debug, Subcommand)]
enum Command {
    /// List one page of request items.
    #[command(after_help=help::examples(LIST))]
    List {
        #[arg(long, default_value_t = 1)]
        page: u32,
        #[arg(long, default_value_t = 25)]
        limit: u32,
        #[arg(long)]
        order: Option<String>,
    },
    /// Read one request item.
    #[command(after_help=help::examples(GET))]
    Get(IdArgs<RequestItemId>),
    /// Create a request item from JSON --input <file|->.
    #[command(after_help=help::examples(CREATE))]
    Create(InputArgs),
    /// Replace a request item from JSON --input <file|->.
    #[command(after_help=help::examples(UPDATE))]
    Update(IdInputArgs<RequestItemId>),
    /// Delete a request item after confirmation.
    #[command(after_help=help::examples(DELETE))]
    Delete(IdArgs<RequestItemId>),
    /// Return the rendered email preview as a JSON string.
    #[command(after_help=help::examples(PREVIEW))]
    EmailPreview(IdArgs<RequestItemId>),
    /// Send the request's emails after confirmation.
    #[command(after_help=help::examples(SEND))]
    SendEmails(IdArgs<RequestItemId>),
    /// Change one request's entity status from JSON input.
    #[command(after_help=help::examples(SET_STATUS))]
    SetStatus(IdInputArgs<RequestItemId>),
    /// Set or clear a request's template document from JSON input.
    #[command(after_help=help::examples(TEMPLATE))]
    SetTemplate(IdInputArgs<RequestItemId>),
    /// Count comments and attachments for IDs in JSON input.
    #[command(after_help=help::examples(COUNTS))]
    Counts(InputArgs),
    /// Automatically generate requests after confirmation.
    #[command(after_help=help::examples(AUTO))]
    Autogenerate(InputArgs),
    /// Change entity status for selected requests from JSON input.
    #[command(after_help=help::examples(BATCH))]
    SetStatusBatch(InputArgs),
    /// Count request workflow statuses for a reporting period.
    #[command(after_help=help::examples(STATUS_COUNTS))]
    StatusCounts {
        #[arg(long)]
        reporting_period_id: ReportingPeriodId,
    },
}
fn insert_schema<T: schemars::JsonSchema>(defs: &mut serde_json::Map<String, Value>) -> Value {
    let mut value = serde_json::to_value(schema_for!(T)).expect("serializable schema");
    let obj = value.as_object_mut().expect("schema object");
    obj.remove("$schema");
    if let Some(Value::Object(additions)) = obj.remove("$defs") {
        for (name, def) in additions {
            if let Some(previous) = defs.insert(name, def.clone()) {
                assert_eq!(previous, def);
            }
        }
    }
    value
}
pub(crate) fn schema() -> Value {
    let mut defs = serde_json::Map::new();
    let item = insert_schema::<RequestItem>(&mut defs);
    let input = insert_schema::<RequestItemInput>(&mut defs);
    let page = insert_schema::<RequestPage>(&mut defs);
    let deleted = insert_schema::<DeleteResult<RequestItemId>>(&mut defs);
    let count = insert_schema::<CountInput>(&mut defs);
    let count_out = insert_schema::<Vec<AttachmentCommentCount>>(&mut defs);
    let auto = insert_schema::<AutogenerateInput>(&mut defs);
    let status = insert_schema::<StatusInput>(&mut defs);
    let batch = insert_schema::<BatchStatusInput>(&mut defs);
    let batch_out = insert_schema::<BatchStatusResult>(&mut defs);
    let template = insert_schema::<TemplateDocumentInput>(&mut defs);
    let status_count = insert_schema::<RequestStatusCount>(&mut defs);
    let transport = json!({"argument":"--input","accepts":["file","stdin"]});
    json!({"$schema":"https://json-schema.org/draft/2020-12/schema", "schemaVersion":1,"resource":"request-item","cardinality":"collection",
      "commands":{
        "list":{"mutates":false,"output":page,"options":[{"name":"--page","type":"integer","default":1},{"name":"--limit","type":"integer","default":25,"maximum":250},{"name":"--order","type":"string"}]},
        "get":{"mutates":false,"idArgument":"<id>","output":item},
        "create":{"mutates":true,"input":input,"inputTransport":transport,"output":item},
        "update":{"mutates":true,"idArgument":"<id>","input":input,"inputTransport":transport,"output":item},
        "delete":{"idArgument":"<id>","mutates":true,"confirmationRequired":true,"output":deleted},
        "email-preview":{"idArgument":"<id>","mutates":false,"output":{"type":"string"}},
        "send-emails":{"idArgument":"<id>","mutates":true,"confirmationRequired":true,"output":item},
        "set-status":{"idArgument":"<id>","mutates":true,"input":status,"inputTransport":transport,"output":item},
        "set-template":{"idArgument":"<id>","mutates":true,"input":template,"inputTransport":transport,"output":item},
        "counts":{"mutates":false,"input":count,"inputTransport":transport,"output":count_out},
        "autogenerate":{"mutates":true,"confirmationRequired":true,"input":auto,"inputTransport":transport,"output":{}},
        "set-status-batch":{"mutates":true,"input":batch,"inputTransport":transport,"output":batch_out},
        "status-counts":{"mutates":false,"options":[{"name":"--reporting-period-id","type":"string","required":true}],"output":status_count}},
      "$defs":defs,"serverManagedFields":["id","dataLandingPageToken","isDefaultEmailBody","dataDocumentId"],
      "example":{"organizationalUnitId":ID,"reportingPeriodId":ID,"itemNumber":1,"description":"Electricity data","emailBody":"Please provide your data.","requestItemStatus":"DRAFT","requestDeadline":"2027-12-31","templateType":"NO_TEMPLATE","emails":["person@example.com"],"activityCategoryId":null}})
}
impl Group {
    pub(crate) async fn run(
        self,
        context: &CommandContext<'_>,
        client: &Client<CompanyScoped>,
    ) -> Result<Value, CliError> {
        let api = client.requests();
        match self.command {
            Command::List { page, limit, order } => {
                to_value(api.list(page, limit, order.as_deref()).await?)
            }
            Command::Get(args) => to_value(api.get(args.id).await?),
            Command::Create(args) => to_value(api.create(&context.read_json(&args.input)?).await?),
            Command::Update(args) => to_value(
                api.update(args.id, &context.read_json(&args.input.input)?)
                    .await?,
            ),
            Command::Delete(args) => {
                context.confirm("Delete this request item?")?;
                to_value(api.delete(args.id).await?)
            }
            Command::EmailPreview(args) => to_value(api.email_preview(args.id).await?),
            Command::SendEmails(args) => {
                context.confirm("Send this request's emails to its recipients?")?;
                to_value(api.send_emails(args.id).await?)
            }
            Command::SetStatus(args) => to_value(
                api.set_status(args.id, &context.read_json(&args.input.input)?)
                    .await?,
            ),
            Command::SetTemplate(args) => to_value(
                api.set_template(args.id, &context.read_json(&args.input.input)?)
                    .await?,
            ),
            Command::Counts(args) => to_value(api.counts(&context.read_json(&args.input)?).await?),
            Command::Autogenerate(args) => {
                let input: AutogenerateInput = context.read_json(&args.input)?;
                if input.keep_old_items {
                    context.confirm("Generate request items for this reporting period?")?;
                } else {
                    context.confirm("Generate request items without keeping existing items for this reporting period?")?;
                }
                to_value(api.autogenerate(&input).await?)
            }
            Command::SetStatusBatch(args) => to_value(
                api.set_status_batch(&context.read_json(&args.input)?)
                    .await?,
            ),
            Command::StatusCounts {
                reporting_period_id,
            } => to_value(api.status_counts(reporting_period_id).await?),
        }
    }
}
#[cfg(test)]
mod tests;
