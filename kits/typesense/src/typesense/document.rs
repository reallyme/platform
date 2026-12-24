// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Typed search document primitives.

use crate::typesense::{TypesenseError, TypesenseRequestReason, error::TypesenseResult};

include!("../generated/native/sdk_typesense_document.rs");

impl DocumentId {
    fn parse_impl(raw: impl Into<String>) -> TypesenseResult<Self> {
        let value = raw.into();
        let trimmed = value.trim();
        let valid = !trimmed.is_empty()
            && !matches!(trimmed, "." | "..")
            && trimmed.chars().all(|character| {
                character.is_ascii_alphanumeric() || matches!(character, '_' | '-' | ':' | '.')
            });

        if !valid {
            return Err(TypesenseError::InvalidRequest {
                reason: TypesenseRequestReason::InvalidDocumentId,
            });
        }

        Ok(Self(trimmed.to_owned()))
    }
}

impl TryFrom<String> for DocumentId {
    type Error = TypesenseError;
    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::parse(value)
    }
}

#[cfg(test)]
#[path = "document_deserialization_tests.rs"]
mod deserialization_tests;
