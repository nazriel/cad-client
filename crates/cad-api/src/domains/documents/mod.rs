//! Presigned document upload and download.
//!
//! Platform authentication is used only to obtain a presigned descriptor.
//! The file transfer itself uses the core's separate storage client, which
//! does not send the session bearer.

use std::path::Path;

use crate::protocol::RequestSpec;
use crate::{Error, ids::RecordId};
use reqwest::Method;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::{Client, CompanyScoped, Result, client::ClientCore, ids::DocumentId};

mod control_plane;
mod model;
mod requests;
mod transfer;

pub use model::{
    DocumentRecordModel, DocumentTransferError, DocumentTransferStage, DocumentUploadRequest,
    PresignedDocument, PresignedUpload, PresignedUploadMethod,
};

use control_plane::{ControlPlane, DocumentControlPlane};
use transfer::{ReqwestStorage, download_file, upload_file};

/// Document metadata.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct Document {
    /// Document ID.
    #[schemars(with = "String")]
    pub id: DocumentId,
    /// Whether the document is read-only.
    pub is_readonly: bool,
    /// Original filename.
    pub file_name: Option<String>,
    /// MIME type, when known.
    pub mimetype: Option<String>,
    /// Size in bytes, when known.
    pub content_length: Option<u64>,
}
/// A record whose documents should be listed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DocumentRecord {
    /// Record ID.
    #[schemars(with = "String")]
    pub record_id: RecordId,
    /// Record type.
    pub record_model: DocumentRecordModel,
}
/// Records to link or unlink.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DocumentRecords {
    /// Nonempty record IDs.
    #[schemars(with = "Vec<String>", length(min = 1))]
    pub record_ids: Vec<RecordId>,
    /// Record type.
    pub record_model: DocumentRecordModel,
}
/// Result of unlinking a document from records.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct DocumentUnlinkResult {
    /// Document ID.
    #[schemars(with = "String")]
    pub document_id: DocumentId,
    /// IDs unlinked.
    #[schemars(with = "Vec<String>")]
    pub unlinked_record_ids: Vec<RecordId>,
    /// Whether the document was deleted.
    pub document_deleted: bool,
}
mod metadata_requests {
    use super::{
        Document, DocumentId, DocumentRecord, DocumentRecords, DocumentUnlinkResult, Method,
        RequestSpec,
    };
    pub(super) fn get(id: DocumentId) -> RequestSpec<(), Document> {
        RequestSpec::new(
            Method::GET,
            format!("/api/documents/v1/documents/{id}"),
            None,
            None,
        )
    }
    pub(super) fn list(record: &DocumentRecord) -> RequestSpec<(), Vec<Document>> {
        let model = serde_json::to_value(record.record_model).expect("enum serialization");
        RequestSpec::new(
            Method::GET,
            "/api/documents/v2/documents",
            Some(vec![
                ("recordId".into(), record.record_id.to_string()),
                (
                    "recordModel".into(),
                    model.as_str().expect("string enum").into(),
                ),
            ]),
            None,
        )
    }
    pub(super) fn link(
        id: DocumentId,
        records: &DocumentRecords,
    ) -> RequestSpec<&DocumentRecords, Document> {
        RequestSpec::new(
            Method::POST,
            format!("/api/documents/v2/documents/{id}/link-records"),
            None,
            Some(records),
        )
    }
    pub(super) fn unlink(
        id: DocumentId,
        records: &DocumentRecords,
    ) -> RequestSpec<&DocumentRecords, DocumentUnlinkResult> {
        RequestSpec::new(
            Method::POST,
            format!("/api/documents/v1/documents/{id}/unlink-records"),
            None,
            Some(records),
        )
    }
}
/// Document-transfer operations.
#[derive(Clone, Copy)]
pub struct Documents<'client> {
    core: &'client ClientCore,
    control_plane: ControlPlane<'client>,
    storage: ReqwestStorage<'client>,
}

impl<'client> Documents<'client> {
    pub(crate) fn new(core: &'client ClientCore) -> Self {
        Self {
            core,
            control_plane: ControlPlane::new(core),
            storage: ReqwestStorage::new(core.storage_client()),
        }
    }

    /// Get document metadata by ID.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn get(&self, id: DocumentId) -> Result<Document> {
        self.core.execute(metadata_requests::get(id)).await
    }
    /// List documents associated with a record.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn list(&self, record: &DocumentRecord) -> Result<Vec<Document>> {
        self.core.execute(metadata_requests::list(record)).await
    }
    /// Link a document to records.
    /// # Errors
    /// Returns an error for an empty list or a failed request.
    pub async fn link(&self, id: DocumentId, records: &DocumentRecords) -> Result<Document> {
        if records.record_ids.is_empty() {
            return Err(Error::InvalidInput {
                message: "recordIds must contain at least one ID".into(),
            });
        }
        self.core
            .execute(metadata_requests::link(id, records))
            .await
    }
    /// Unlink a document from records; the service may delete the document.
    /// # Errors
    /// Returns an error for an empty list or a failed request.
    pub async fn unlink(
        &self,
        id: DocumentId,
        records: &DocumentRecords,
    ) -> Result<DocumentUnlinkResult> {
        if records.record_ids.is_empty() {
            return Err(Error::InvalidInput {
                message: "recordIds must contain at least one ID".into(),
            });
        }
        self.core
            .execute(metadata_requests::unlink(id, records))
            .await
    }

    /// Creates a document record and obtains a presigned upload URL.
    ///
    /// # Errors
    ///
    /// Returns [`crate::Error`] for transport, protocol, authentication, or API failures.
    pub async fn prepare_upload(&self, input: &DocumentUploadRequest) -> Result<PresignedUpload> {
        self.control_plane.prepare_upload(input).await
    }

    /// Obtains a presigned download URL for an existing document.
    ///
    /// # Errors
    ///
    /// Returns [`crate::Error`] for transport, protocol, authentication, or API failures.
    pub async fn prepare_download(&self, id: DocumentId) -> Result<PresignedDocument> {
        self.control_plane.prepare_download(id).await
    }

    /// Streams a local file to unauthenticated external storage.
    ///
    /// The local file is opened before creating the remote document record.
    /// If the storage POST fails, the returned error contains the created
    /// document identifier and no automatic cleanup is attempted.
    ///
    /// # Errors
    ///
    /// Returns [`DocumentTransferError`] for local I/O, API, and storage failures.
    pub async fn upload_file(
        &self,
        input: &DocumentUploadRequest,
        source: impl AsRef<Path>,
    ) -> std::result::Result<PresignedDocument, DocumentTransferError> {
        upload_file(&self.control_plane, &self.storage, input, source.as_ref()).await
    }

    /// Streams a document from unauthenticated external storage to a local file.
    ///
    /// Callers that require atomic replacement should pass a temporary path and
    /// rename it after this method succeeds.
    ///
    /// # Errors
    ///
    /// Returns [`DocumentTransferError`] for local I/O, API, and storage failures.
    pub async fn download_file(
        &self,
        id: DocumentId,
        destination: impl AsRef<Path>,
    ) -> std::result::Result<PresignedDocument, DocumentTransferError> {
        download_file(&self.control_plane, &self.storage, id, destination.as_ref()).await
    }
}

impl Client<CompanyScoped> {
    /// Accesses presigned document transfer operations.
    #[must_use]
    pub fn documents(&self) -> Documents<'_> {
        Documents::new(self.core())
    }
}

#[cfg(test)]
mod tests;
