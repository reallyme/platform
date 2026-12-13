// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Typed field identifiers used in search queries, filters, and sort clauses.

use serde::{Deserialize, Serialize};
use std::num::NonZeroU8;
use thiserror::Error;

use crate::typesense::{TypesenseError, TypesenseRequestReason, error::TypesenseResult};

const MAX_QUERY_FIELDS: usize = 8;

/// Validated field identifier for search query parameters.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String")]
pub struct SearchFieldName(String);

impl SearchFieldName {
    /// Parses a field name that is safe to use in search, filter, and sort clauses.
    pub fn parse(raw: impl Into<String>) -> TypesenseResult<Self> {
        let value = raw.into();
        let trimmed = value.trim();
        let valid = !trimmed.is_empty()
            && trimmed.chars().all(|character| {
                character.is_ascii_alphanumeric() || matches!(character, '_' | '-' | '.')
            });

        if !valid {
            return Err(TypesenseError::InvalidRequest {
                reason: TypesenseRequestReason::InvalidSearchFieldName,
            });
        }

        Ok(Self(trimmed.to_owned()))
    }

    /// Returns the validated field name.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Non-empty bounded list of search fields used for `query_by`.
#[derive(Clone, PartialEq, Eq)]
pub struct SearchFields {
    fields: Vec<SearchFieldName>,
    query_by_parameter: String,
}

impl SearchFields {
    /// Maximum number of query fields supported by the kit.
    pub const MAX_FIELDS: usize = MAX_QUERY_FIELDS;

    /// Creates a bounded non-empty list of query fields.
    pub fn new(fields: Vec<SearchFieldName>) -> TypesenseResult<Self> {
        if fields.is_empty() {
            return Err(TypesenseError::InvalidRequest {
                reason: TypesenseRequestReason::EmptyQueryFields,
            });
        }

        if fields.len() > Self::MAX_FIELDS {
            return Err(TypesenseError::InvalidRequest {
                reason: TypesenseRequestReason::TooManyQueryFields,
            });
        }

        let query_by_parameter = encode_field_names(&fields);

        Ok(Self {
            fields,
            query_by_parameter,
        })
    }

    /// Returns the validated field list.
    #[must_use]
    pub fn fields(&self) -> &[SearchFieldName] {
        &self.fields
    }

    /// Returns the Typesense `query_by` parameter value.
    #[must_use]
    pub fn to_query_by_parameter(&self) -> &str {
        self.query_by_parameter.as_str()
    }
}

/// Non-empty list of document fields to include in or exclude from search hits.
///
/// Use the multi-search JSON body when the projection and other parameters
/// together exceed Typesense's GET query limit.
#[derive(Clone, PartialEq, Eq)]
pub struct SearchProjectionFields(String);

impl SearchProjectionFields {
    /// Maximum number of fields in one include or exclude projection.
    pub const MAX_FIELDS: usize = 128;

    /// Maximum byte length of the comma-separated projection before URL encoding.
    pub const MAX_PARAMETER_BYTES: usize = 4_096;

    /// Validates and encodes an ordered list of document field names.
    pub fn new(fields: &[SearchFieldName]) -> Result<Self, SearchProjectionErrorReason> {
        let separators = fields
            .len()
            .checked_sub(1)
            .ok_or(SearchProjectionErrorReason::EmptyFields)?;
        if fields.len() > Self::MAX_FIELDS {
            return Err(SearchProjectionErrorReason::TooManyFields);
        }

        // Single searches send projections in the URL, so bound the encoding
        // before allocating it even when the field count is small.
        fields.iter().try_fold(separators, |bytes, field| {
            bytes
                .checked_add(field.as_str().len())
                .filter(|&length| length <= Self::MAX_PARAMETER_BYTES)
                .ok_or(SearchProjectionErrorReason::ParameterTooLong)
        })?;

        Ok(Self(encode_field_names(fields)))
    }

    /// Returns the comma-separated Typesense projection parameter.
    #[must_use]
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

/// Validation failure for a search response projection.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
#[non_exhaustive]
pub enum SearchProjectionErrorReason {
    /// A projection must name at least one field.
    #[error("search projection is empty")]
    EmptyFields,
    /// A projection exceeds the supported field count.
    #[error("search projection contains too many fields")]
    TooManyFields,
    /// A projection exceeds the supported parameter length.
    #[error("search projection parameter is too long")]
    ParameterTooLong,
}

fn encode_field_names(fields: &[SearchFieldName]) -> String {
    fields
        .iter()
        .map(SearchFieldName::as_str)
        .collect::<Vec<_>>()
        .join(",")
}

/// Positive per-field weights aligned with a validated query field list.
#[derive(Clone, PartialEq, Eq)]
pub struct SearchQueryWeights {
    parameter: String,
}

impl SearchQueryWeights {
    /// Creates weights in the same order as the query fields.
    pub fn new(fields: &SearchFields, weights: Vec<NonZeroU8>) -> TypesenseResult<Self> {
        if weights.len() != fields.fields().len() {
            return Err(TypesenseError::InvalidRequest {
                reason: TypesenseRequestReason::InvalidQueryWeights,
            });
        }
        let parameter = weights
            .iter()
            .map(NonZeroU8::to_string)
            .collect::<Vec<_>>()
            .join(",");
        Ok(Self { parameter })
    }

    /// Returns the validated Typesense query-weight parameter.
    pub fn as_str(&self) -> &str {
        self.parameter.as_str()
    }
}

#[cfg(test)]
#[path = "field_tests.rs"]
mod tests;

impl TryFrom<String> for SearchFieldName {
    type Error = TypesenseError;
    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::parse(value)
    }
}

#[cfg(test)]
#[path = "field_deserialization_tests.rs"]
mod deserialization_tests;
