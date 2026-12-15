//! Read and manage record comments.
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
    domains::comments::{Comment, CommentBatch, CommentContent, CommentCreate, CommentRecord},
    ids::CommentId,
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
const GET: &[Example] = &[Example::new(
    "cad-cli --output json comment get 00000000-0000-0000-0000-000000000001",
    "Get a comment by ID",
)];
const READ: &[Example] = &[Example::new(
    "cad-cli --output json comment read-record --input record.json",
    "Read a record's comment",
)];
const CREATE: &[Example] = &[Example::new(
    "cad-cli --output json comment create --input comment.json",
    "Create a comment",
)];
const BATCH: &[Example] = &[Example::new(
    "cad-cli --output json comment create-batch --input comments.json",
    "Create comments in a batch",
)];
const UPDATE: &[Example] = &[Example::new(
    "cad-cli --output json comment update 00000000-0000-0000-0000-000000000001 --input content.json",
    "Replace comment text",
)];
const DELETE: &[Example] = &[Example::new(
    "cad-cli --output json comment delete 00000000-0000-0000-0000-000000000001 --yes",
    "Delete a comment",
)];
const DELETE_RECORD: &[Example] = &[Example::new(
    "cad-cli --output json comment delete-record --input record.json --yes",
    "Delete a record's comment",
)];
#[derive(Debug, Subcommand)]
enum Command {
    /// Get a comment by ID.
    #[command(after_help=help::examples(GET))]
    Get(IdArgs<CommentId>),
    /// Read a record's comment from JSON --input <file|->; returns null if absent.
    #[command(after_help=help::examples(READ))]
    ReadRecord(InputArgs),
    /// Create a comment from JSON --input <file|->.
    #[command(after_help=help::examples(CREATE))]
    Create(InputArgs),
    /// Create comments from a JSON batch --input <file|->.
    #[command(after_help=help::examples(BATCH))]
    CreateBatch(InputArgs),
    /// Replace comment text from JSON --input <file|->.
    #[command(after_help=help::examples(UPDATE))]
    Update(IdInputArgs<CommentId>),
    /// Delete a comment after confirmation.
    #[command(after_help=help::examples(DELETE))]
    Delete(IdArgs<CommentId>),
    /// Delete a record's comment after confirmation, using JSON --input <file|->.
    #[command(after_help=help::examples(DELETE_RECORD))]
    DeleteRecord(InputArgs),
}
pub(crate) fn schema() -> Value {
    let mut defs = Map::new();
    let mut extract = |s: schemars::Schema| {
        let mut v = serde_json::to_value(s).expect("schema");
        let obj = v.as_object_mut().expect("object");
        obj.remove("$schema");
        if let Some(Value::Object(items)) = obj.remove("$defs") {
            for (k, v) in items {
                if let Some(old) = defs.insert(k, v.clone()) {
                    assert_eq!(old, v);
                }
            }
        }
        v
    };
    let item = extract(schema_for!(Comment));
    let optional = extract(schema_for!(Option<Comment>));
    let record = extract(schema_for!(CommentRecord));
    let create = extract(schema_for!(CommentCreate));
    let batch = extract(schema_for!(CommentBatch));
    let content = extract(schema_for!(CommentContent));
    let batch_out = extract(schema_for!(Vec<Comment>));
    json!({"$schema":"https://json-schema.org/draft/2020-12/schema","schemaVersion":1,"resource":"comment","cardinality":"collection","commands":{"get":{"mutates":false,"idArgument":"<id>","output":item},"read-record":{"mutates":false,"input":record,"inputTransport":{"argument":"--input","accepts":["file","stdin"]},"output":optional},"create":{"mutates":true,"input":create,"inputTransport":{"argument":"--input","accepts":["file","stdin"]},"output":item},"create-batch":{"mutates":true,"input":batch,"inputTransport":{"argument":"--input","accepts":["file","stdin"]},"output":batch_out},"update":{"mutates":true,"idArgument":"<id>","input":content,"inputTransport":{"argument":"--input","accepts":["file","stdin"]},"output":item},"delete":{"mutates":true,"idArgument":"<id>","confirmationRequired":true,"output":{"type":"null"}},"delete-record":{"mutates":true,"confirmationRequired":true,"input":record,"inputTransport":{"argument":"--input","accepts":["file","stdin"]},"output":{"type":"null"}}},"$defs":defs,"serverManagedFields":["id"],"example":{"content":"Example comment","recordId":"00000000-0000-0000-0000-000000000001","recordModel":"RISK_UNIT"}})
}
impl Group {
    pub(crate) async fn run(
        self,
        ctx: &CommandContext<'_>,
        client: &Client<CompanyScoped>,
    ) -> Result<Value, CliError> {
        let h = client.comments();
        match self.command {
            Command::Get(a) => to_value(h.get(a.id).await?),
            Command::ReadRecord(a) => {
                let x: CommentRecord = ctx.read_json(&a.input)?;
                to_value(h.read_record(&x).await?)
            }
            Command::Create(a) => {
                let x: CommentCreate = ctx.read_json(&a.input)?;
                to_value(h.create(&x).await?)
            }
            Command::CreateBatch(a) => {
                let x: CommentBatch = ctx.read_json(&a.input)?;
                to_value(h.create_batch(&x).await?)
            }
            Command::Update(a) => {
                let x: CommentContent = ctx.read_json(&a.input.input)?;
                to_value(h.update(a.id, &x).await?)
            }
            Command::Delete(a) => {
                ctx.confirm("Delete this comment?")?;
                to_value(h.delete(a.id).await?)
            }
            Command::DeleteRecord(a) => {
                let x: CommentRecord = ctx.read_json(&a.input)?;
                ctx.confirm("Delete this record's comment?")?;
                to_value(h.delete_record(&x).await?)
            }
        }
    }
}
#[cfg(test)]
mod tests;
