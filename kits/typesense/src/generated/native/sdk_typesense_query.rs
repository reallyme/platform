// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/typesense_sdk_typesense_query.proto. Do not edit.

/// Validated search-as-you-type query.
#[derive(Clone, PartialEq, Eq)]
pub struct SearchQuery(String);

impl SearchQuery {
    /// Parses and normalizes user search text.
    pub fn parse(raw: impl AsRef<str>) -> TypesenseResult<Self> {
        Self::parse_impl(raw)
    }

    /// Returns the query value.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
