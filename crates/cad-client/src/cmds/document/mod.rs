mod download;
mod upload;

#[cfg(test)]
mod tests;

use crate::cli::args::{IdArgs, IdInputArgs, InputArgs};
use crate::output::to_value;
use cad_api::{
    Client, CompanyScoped,
    domains::documents::{
        Document, DocumentRecord, DocumentRecords, DocumentUnlinkResult, DocumentUploadRequest,
    },
    ids::{CompanyId, DocumentId},
};
use clap::{Args, Subcommand};
use schemars::schema_for;
use serde_json::Value;
use serde_json::{Map, json};

use crate::app::context::CommandContext;
use crate::cli::help::{self, Example};
use crate::error::CliError;
use crate::exec::documents::DocumentsPort;

#[derive(Debug, Args)]
#[command(arg_required_else_help = true)]
pub struct Group {
    #[command(subcommand)]
    pub(crate) command: Command,
}

const UPLOAD_EXAMPLES: &[Example] = &[
    Example::new(
        "cad-cli document upload --file invoice.pdf",
        "Upload a file and print the new document ID",
    ),
    Example::new(
        "cad-cli document upload --file invoice.pdf --input metadata.json",
        "Upload a file with extra document metadata",
    ),
];

const DOWNLOAD_EXAMPLES: &[Example] = &[
    Example::new(
        "cad-cli document download 00000000-0000-0000-0000-000000000001 --out invoice.pdf",
        "Download a document to a new file",
    ),
    Example::new(
        "cad-cli document download 00000000-0000-0000-0000-000000000001 --out invoice.pdf --force",
        "Replace the file if it already exists",
    ),
];

const GET_EXAMPLES: &[Example] = &[Example::new(
    "cad-cli --output json document get 00000000-0000-0000-0000-000000000001",
    "Read document metadata",
)];
const LIST_EXAMPLES: &[Example] = &[Example::new(
    "cad-cli --output json document list --input record.json",
    "List documents attached to a record",
)];
const LINK_EXAMPLES: &[Example] = &[Example::new(
    "cad-cli --output json document link 00000000-0000-0000-0000-000000000001 --input records.json",
    "Link a document to records",
)];
const UNLINK_EXAMPLES: &[Example] = &[Example::new(
    "cad-cli --output json document unlink 00000000-0000-0000-0000-000000000001 --input records.json --yes",
    "Unlink a document from records",
)];

#[derive(Debug, Subcommand)]
pub(crate) enum Command {
    /// Get document metadata by ID.
    #[command(after_help = help::examples(GET_EXAMPLES))]
    Get(IdArgs<DocumentId>),
    /// List documents for a record from JSON --input <file|->.
    #[command(after_help = help::examples(LIST_EXAMPLES))]
    List(InputArgs),
    /// Link a document to records from JSON --input <file|->.
    #[command(after_help = help::examples(LINK_EXAMPLES))]
    Link(IdInputArgs<DocumentId>),
    /// Unlink a document from records after confirmation; this can delete the document.
    #[command(after_help = help::examples(UNLINK_EXAMPLES))]
    Unlink(IdInputArgs<DocumentId>),
    /// Stream a local file to CAD object storage.
    #[command(after_help = help::examples(UPLOAD_EXAMPLES))]
    Upload(upload::Options),
    /// Download a document using a presigned storage URL.
    #[command(after_help = help::examples(DOWNLOAD_EXAMPLES))]
    Download(download::Options),
}

impl Group {
    pub(crate) async fn run(
        self,
        context: &CommandContext<'_>,
        port: &impl DocumentsPort,
        client: &Client<CompanyScoped>,
        company_id: CompanyId,
    ) -> Result<Value, CliError> {
        match self.command {
            Command::Get(a) => to_value(client.documents().get(a.id).await?),
            Command::List(a) => {
                let x: DocumentRecord = context.read_json(&a.input)?;
                to_value(client.documents().list(&x).await?)
            }
            Command::Link(a) => {
                let x: DocumentRecords = context.read_json(&a.input.input)?;
                to_value(client.documents().link(a.id, &x).await?)
            }
            Command::Unlink(a) => {
                let x: DocumentRecords = context.read_json(&a.input.input)?;
                context.confirm("Unlink this document? The service may delete it.")?;
                to_value(client.documents().unlink(a.id, &x).await?)
            }
            Command::Upload(options) => upload::run(options, context, port, company_id).await,
            Command::Download(options) => download::run(options, context, port).await,
        }
    }
}

/// Offline document command contract.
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
    let item = extract(schema_for!(Document));
    let list = extract(schema_for!(Vec<Document>));
    let record = extract(schema_for!(DocumentRecord));
    let records = extract(schema_for!(DocumentRecords));
    let unlink = extract(schema_for!(DocumentUnlinkResult));
    let upload = extract(schema_for!(DocumentUploadRequest));
    json!({"$schema":"https://json-schema.org/draft/2020-12/schema","schemaVersion":1,"resource":"document","cardinality":"collection","commands":{"get":{"mutates":false,"idArgument":"<id>","output":item},"list":{"mutates":false,"input":record,"inputTransport":{"argument":"--input","accepts":["file","stdin"]},"output":list},"link":{"mutates":true,"idArgument":"<id>","input":records,"inputTransport":{"argument":"--input","accepts":["file","stdin"]},"output":item},"unlink":{"mutates":true,"idArgument":"<id>","input":records,"inputTransport":{"argument":"--input","accepts":["file","stdin"]},"confirmationRequired":true,"output":unlink},"upload":{"mutates":true,"input":upload,"fileArgument":"--file","inputTransport":{"argument":"--input","accepts":["file","stdin"]},"output":{"type":"object","required":["id","file"],"properties":{"id":{"type":"string"},"file":{"type":"string"}}}},"download":{"mutates":false,"idArgument":"<id>","output":{"type":"object","required":["id","path"],"properties":{"id":{"type":"string"},"path":{"type":"string"}}}}},"$defs":defs,"example":{"recordId":"00000000-0000-0000-0000-000000000001","recordModel":"RISK_UNIT"}})
}
