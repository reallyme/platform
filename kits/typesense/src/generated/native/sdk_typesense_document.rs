// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/typesense_sdk_typesense_document.proto. Do not edit.

/// Validated Typesense document id.
#[derive(
    Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize,
)]
#[serde(try_from = "String")]
pub struct DocumentId(String);

/// Trait implemented by documents that can be written to a Typesense collection.
///
/// This trait is intended for static dispatch in generic indexing helpers. It is
/// not designed as a trait-object API.
pub trait SearchDocument: serde::Serialize + Send + Sync {
    /// Returns the document id used by Typesense.
    fn document_id(&self) -> &DocumentId;
}

impl DocumentId {
    /// Parses a document id.
    pub fn parse(raw: impl Into<String>) -> TypesenseResult<Self> {
        Self::parse_impl(raw)
    }

    /// Returns the id as a string slice.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
