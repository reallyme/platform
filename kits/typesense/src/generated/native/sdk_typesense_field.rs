// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/typesense_sdk_typesense_field.proto. Do not edit.

/// Validated field identifier for search query parameters.
#[derive(
    Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize,
)]
#[serde(try_from = "String")]
pub struct SearchFieldName(String);

/// Non-empty bounded list of search fields used for `query_by`.
#[derive(Clone, PartialEq, Eq)]
pub struct SearchFields {
    fields: Vec<SearchFieldName>,
    query_by_parameter: String,
}

/// Non-empty list of document fields to include in or exclude from search hits.
///
/// Use the multi-search JSON body when the projection and other parameters
/// together exceed Typesense's GET query limit.
#[derive(Clone, PartialEq, Eq)]
pub struct SearchProjectionFields(String);

/// Positive per-field weights aligned with a validated query field list.
#[derive(Clone, PartialEq, Eq)]
pub struct SearchQueryWeights {
    parameter: String,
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

impl SearchFieldName {
    /// Parses a field name that is safe to use in search, filter, and sort clauses.
    pub fn parse(raw: impl Into<String>) -> TypesenseResult<Self> {
        Self::parse_impl(raw)
    }

    /// Returns the validated field name.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

const _: fn(Vec<SearchFieldName>) -> TypesenseResult<SearchFields> = SearchFields::new;

const _: fn(&SearchFields) -> &str = SearchFields::to_query_by_parameter;

impl SearchFields {
    /// Maximum number of query fields supported by the kit.
    pub const MAX_FIELDS: usize = MAX_QUERY_FIELDS;

    /// Returns the validated field list.
    #[must_use]
    pub fn fields(&self) -> &[SearchFieldName] {
        &self.fields
    }
}

const _: fn(&[SearchFieldName]) -> Result<SearchProjectionFields, SearchProjectionErrorReason> =
    SearchProjectionFields::new;

const _: fn(&SearchProjectionFields) -> &str = SearchProjectionFields::as_str;

impl SearchProjectionFields {
    /// Maximum number of fields in one include or exclude projection.
    pub const MAX_FIELDS: usize = 128;

    /// Maximum byte length of the comma-separated projection before URL encoding.
    pub const MAX_PARAMETER_BYTES: usize = 4096;
}

const _: fn(&SearchFields, Vec<NonZeroU8>) -> TypesenseResult<SearchQueryWeights> =
    SearchQueryWeights::new;

const _: fn(&SearchQueryWeights) -> &str = SearchQueryWeights::as_str;
