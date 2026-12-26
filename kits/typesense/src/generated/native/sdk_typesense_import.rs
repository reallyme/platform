// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/typesense_sdk_typesense_import.proto. Do not edit.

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
    /// Creates a non-empty import batch.
    pub fn new(documents: Vec<T>) -> TypesenseResult<Self> {
        Self::new_impl(documents)
    }

    /// Returns the documents in this batch.
    #[must_use]
    pub fn documents(&self) -> &[T] {
        &self.documents
    }
}

const _: fn(&str) -> TypesenseResult<ImportResult> = self::parse_import_response_jsonl;
