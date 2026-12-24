// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Bulk import request and response helpers.

use crate::typesense::{
    DocumentId, SearchDocument, TypesenseError, TypesenseRequestReason, TypesenseTransportReason,
    error::TypesenseResult,
};

const MAX_DOCUMENTS_PER_BATCH: usize = 1_000;
const MAX_IMPORT_ERROR_MESSAGE_LENGTH: usize = 512;

include!("../generated/native/sdk_typesense_import.rs");

impl ImportAction {
    /// Returns the Typesense wire value.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Upsert => "upsert",
            Self::Create => "create",
            Self::Update => "update",
            Self::Emplace => "emplace",
        }
    }
}

impl<T> ImportBatch<T>
where
    T: SearchDocument,
{
    fn new_impl(documents: Vec<T>) -> TypesenseResult<Self> {
        if documents.is_empty() {
            return Err(TypesenseError::InvalidRequest {
                reason: TypesenseRequestReason::EmptyImportBatch,
            });
        }

        if documents.len() > MAX_DOCUMENTS_PER_BATCH {
            return Err(TypesenseError::InvalidRequest {
                reason: TypesenseRequestReason::ImportBatchTooLarge,
            });
        }

        Ok(Self { documents })
    }
}

impl ImportResult {
    pub(crate) fn validate_expected_count(self, expected: usize) -> TypesenseResult<Self> {
        if self.lines.len() != expected {
            return Err(TypesenseError::Transport {
                reason: TypesenseTransportReason::InvalidResponseBody,
            });
        }
        Ok(self)
    }
}

/// Parses the newline-delimited Typesense import response body.
pub fn parse_import_response_jsonl(body: &str) -> TypesenseResult<ImportResult> {
    let mut lines = Vec::new();

    for raw_line in body.lines() {
        if raw_line.trim().is_empty() {
            continue;
        }

        let line = RawImportLine::decode(raw_line)?;
        lines.push(ImportLine::try_from(line)?);
    }

    Ok(ImportResult { lines })
}

include!("../generated/import.rs");

impl TryFrom<RawImportLine> for ImportLine {
    type Error = TypesenseError;

    fn try_from(value: RawImportLine) -> Result<Self, Self::Error> {
        let id =
            value
                .id
                .map(DocumentId::parse)
                .transpose()
                .map_err(|_| TypesenseError::Transport {
                    reason: TypesenseTransportReason::InvalidResponseBody,
                })?;

        Ok(Self {
            success: value.success,
            id,
            failure_reason: value.error.as_deref().map(classify_import_failure_reason),
            failure_message_length: value.error.as_deref().map(bounded_message_length),
            had_document_payload: value.document.is_some(),
        })
    }
}

fn bounded_message_length(message: &str) -> u16 {
    let bounded = message.len().min(MAX_IMPORT_ERROR_MESSAGE_LENGTH);
    u16::try_from(bounded).unwrap_or(u16::MAX)
}

fn classify_import_failure_reason(message: &str) -> ImportFailureReason {
    let normalized = message.to_ascii_lowercase();

    if normalized.contains("already exists") || normalized.contains("duplicate") {
        ImportFailureReason::DocumentAlreadyExists
    } else if normalized.contains("not found") || normalized.contains("could not find a document") {
        ImportFailureReason::DocumentNotFound
    } else if normalized.contains("schema")
        || normalized.contains("facet")
        || normalized.contains("sort field")
    {
        ImportFailureReason::SchemaViolation
    } else if normalized.contains("field") {
        ImportFailureReason::InvalidField
    } else if normalized.contains("unauthorized")
        || normalized.contains("forbidden")
        || normalized.contains("api key")
    {
        ImportFailureReason::AuthorizationFailed
    } else if normalized.contains("rate limit") || normalized.contains("too many requests") {
        ImportFailureReason::RateLimited
    } else if normalized.contains("collection") {
        ImportFailureReason::CollectionUnavailable
    } else if normalized.contains("payload too large") || normalized.contains("request too large") {
        ImportFailureReason::PayloadTooLarge
    } else if normalized.contains("invalid") || normalized.contains("malformed") {
        ImportFailureReason::InvalidRequest
    } else {
        ImportFailureReason::Unknown
    }
}

#[cfg(test)]
#[path = "import_tests.rs"]
mod tests;
