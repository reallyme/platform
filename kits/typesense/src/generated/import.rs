// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/typesense/v1/typesense.proto. Do not edit.
#[derive(serde::Deserialize)]
struct RawImportLine {
    success: bool,
    id: Option<String>,
    error: Option<String>,
    document: Option<serde_json::Value>,
}

/// A batch of documents to import.
pub struct ImportBatch<T> {
    documents: Vec<T>,
}

/// One line of the Typesense JSONL import response.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportLine {
    /// Whether this line succeeded.
    pub success: bool,
    /// Document id returned by Typesense when available.
    pub id: Option<DocumentId>,
    /// Stable failure classification when Typesense rejected this document.
    pub failure_reason: Option<ImportFailureReason>,
    /// Bounded length of the upstream failure message when present.
    pub failure_message_length: Option<u16>,
    /// Whether Typesense included a document payload in the failure response.
    pub had_document_payload: bool,
}

/// Parsed import result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportResult {
    /// Per-document import outcomes.
    pub lines: Vec<ImportLine>,
}

impl RawImportLine {
    fn decode(line: &str) -> TypesenseResult<Self> {
        serde_json::from_str(line).map_err(|_| TypesenseError::Transport {
            reason: TypesenseTransportReason::InvalidResponseBody,
        })
    }
}

impl<T: SearchDocument> ImportBatch<T> {
    pub(super) fn encode_lines(&self) -> TypesenseResult<bytes::Bytes> {
        let mut writer = super::request_body::DocumentBuffer::default();
        for document in self.documents() {
            writer.append(document)?;
            writer.finish_line()?;
        }
        Ok(writer.finish())
    }
}
/// Typesense import action.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImportAction {
    /// Create missing documents and update existing documents.
    Upsert,
    /// Create only missing documents.
    Create,
    /// Update only existing documents.
    Update,
    /// Create missing documents without altering existing fields omitted from the payload.
    Emplace,
}
/// Stable classification of per-document import failures.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImportFailureReason {
    /// Typesense reported a duplicate or already-existing document.
    DocumentAlreadyExists,
    /// Typesense reported a missing document for update-only operations.
    DocumentNotFound,
    /// Typesense rejected one or more fields in the document.
    InvalidField,
    /// Typesense rejected the request due to collection schema constraints.
    SchemaViolation,
    /// Typesense rejected the request due to authorization.
    AuthorizationFailed,
    /// Typesense reported rate limiting.
    RateLimited,
    /// Typesense rejected the request because the collection was unavailable.
    CollectionUnavailable,
    /// Typesense rejected the request because the payload was too large.
    PayloadTooLarge,
    /// Typesense rejected the request as invalid without a more specific category.
    InvalidRequest,
    /// Typesense returned an unclassified failure message.
    Unknown,
}
