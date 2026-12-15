use std::fmt;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use url::Url;
use uuid::Uuid;

use crate::{
    Error,
    ids::{CompanyId, DocumentId},
};

/// Request used to create a document record and obtain its upload URL.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DocumentUploadRequest {
    /// Original file name stored with the document.
    #[serde(default)]
    pub file_name: String,
    /// Content type of the file.
    #[serde(default = "default_content_type")]
    pub content_type: String,
    /// File size in bytes.
    #[serde(default)]
    pub content_length: u64,
    /// IDs of records to attach the document to.
    #[serde(default)]
    #[schemars(with = "Vec<String>")]
    pub record_ids: Vec<Uuid>,
    /// Type of the attached records, if any.
    #[serde(default)]
    pub record_model: Option<DocumentRecordModel>,
    /// Explicit document-owning company, when applicable.
    #[serde(default)]
    #[schemars(with = "Option<String>")]
    pub company_id: Option<CompanyId>,
}

fn default_content_type() -> String {
    "application/octet-stream".to_owned()
}

impl DocumentUploadRequest {
    /// Creates an unattached document upload request.
    #[must_use]
    pub fn new(file_name: impl Into<String>) -> Self {
        Self {
            file_name: file_name.into(),
            content_type: "application/octet-stream".to_owned(),
            content_length: 0,
            record_ids: Vec::new(),
            record_model: None,
            company_id: None,
        }
    }
}

/// Type of record associated with a document.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum DocumentRecordModel {
    /// AI extraction record.
    AiExtraction,
    /// Allocation key.
    AllocationKey,
    /// Business metric value.
    BusinessMetricValue,
    /// Emission factor.
    EmissionFactor,
    /// Inventory import.
    InventoryLinesImport,
    /// Manipulation.
    Manipulation,
    /// Matching request.
    MatchingRequest,
    /// Measurement.
    Measurement,
    /// Product.
    Product,
    /// Report theme.
    ReportTheme,
    /// Request item.
    RequestItem,
    /// Risk unit.
    RiskUnit,
    /// Simulation.
    Simulation,
    /// System theme.
    SystemTheme,
    /// Target set.
    TargetSet,
}

/// Presigned multipart upload descriptor. Fields and URL are credentials.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PresignedUpload {
    /// Document identifier.
    pub id: DocumentId,
    /// Storage destination.
    pub url: Url,
    /// Signed form fields.
    pub fields: std::collections::BTreeMap<String, String>,
    /// HTTP method supplied by the platform.
    #[serde(default = "post_method")]
    pub method: PresignedUploadMethod,
    /// Expiration timestamp.
    pub expires_at: String,
}
fn post_method() -> PresignedUploadMethod {
    PresignedUploadMethod::Post
}
/// HTTP method allowed for a presigned upload.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PresignedUploadMethod {
    /// A multipart POST to object storage.
    #[serde(rename = "POST")]
    Post,
}
impl fmt::Debug for PresignedUpload {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PresignedUpload")
            .field("id", &self.id)
            .field("url", &"<redacted>")
            .field("fields", &"<redacted>")
            .finish_non_exhaustive()
    }
}

/// A document identifier and short-lived storage URL.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PresignedDocument {
    /// Short-lived external storage URL. Never log its query string.
    pub url: Url,
    /// Platform document identifier.
    pub id: DocumentId,
}

impl fmt::Debug for PresignedDocument {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("PresignedDocument")
            .field("id", &self.id)
            .field("url", &"<redacted presigned URL>")
            .finish()
    }
}

/// Stage at which a high-level document transfer failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum DocumentTransferStage {
    /// Opening or inspecting the local upload source.
    OpenUploadSource,
    /// Creating the document record and presigned upload descriptor.
    PrepareUpload,
    /// Uploading bytes to external storage.
    Upload,
    /// Creating the presigned download descriptor.
    PrepareDownload,
    /// Creating the local download destination.
    CreateDownloadDestination,
    /// Downloading bytes from external storage.
    Download,
}

impl fmt::Display for DocumentTransferStage {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::OpenUploadSource => "opening upload source",
            Self::PrepareUpload => "preparing upload",
            Self::Upload => "uploading to storage",
            Self::PrepareDownload => "preparing download",
            Self::CreateDownloadDestination => "creating download destination",
            Self::Download => "downloading from storage",
        })
    }
}

/// Failure from a high-level document transfer.
#[derive(Debug, thiserror::Error)]
#[error("document transfer failed while {stage}: {message}")]
pub struct DocumentTransferError {
    stage: DocumentTransferStage,
    document_id: Option<DocumentId>,
    message: String,
}

impl DocumentTransferError {
    pub(super) fn api(
        stage: DocumentTransferStage,
        document_id: Option<DocumentId>,
        error: &Error,
    ) -> Self {
        Self::message(stage, document_id, error)
    }

    pub(super) fn transfer(
        stage: DocumentTransferStage,
        document_id: DocumentId,
        error: &impl fmt::Display,
    ) -> Self {
        Self::message(stage, Some(document_id), error)
    }

    pub(super) fn io(
        stage: DocumentTransferStage,
        document_id: Option<DocumentId>,
        error: &std::io::Error,
    ) -> Self {
        Self::message(stage, document_id, error)
    }

    fn message(
        stage: DocumentTransferStage,
        document_id: Option<DocumentId>,
        error: &impl fmt::Display,
    ) -> Self {
        Self {
            stage,
            document_id,
            message: error.to_string(),
        }
    }

    /// Failed transfer stage.
    #[must_use]
    pub const fn stage(&self) -> DocumentTransferStage {
        self.stage
    }

    /// Document already created by the platform, if known.
    ///
    /// A value is present for storage upload failures so callers can report
    /// the orphaned record without automatically deleting it.
    #[must_use]
    pub const fn document_id(&self) -> Option<DocumentId> {
        self.document_id
    }
}

#[cfg(test)]
mod tests {
    use url::Url;
    use uuid::Uuid;

    use crate::ids::DocumentId;

    use super::PresignedDocument;

    #[test]
    fn debug_redacts_the_entire_presigned_url() {
        let descriptor = PresignedDocument {
            id: DocumentId::from(Uuid::nil()),
            url: Url::parse("https://storage.invalid/object?X-Amz-Signature=secret")
                .expect("valid fixture URL"),
        };
        let debug = format!("{descriptor:?}");

        assert!(!debug.contains("secret"));
        assert!(!debug.contains("X-Amz"));
        assert!(debug.contains("redacted"));
    }
}
