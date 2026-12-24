// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/typesense_sdk_typesense_filter.proto. Do not edit.

/// Validated string literal for filter expressions.
#[derive(Clone)]
pub struct TextFilterValue(Zeroizing<String>);

/// Finite floating-point value allowed in a filter expression.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FiniteFilterFloat(f64);

/// Prevalidated Typesense filter expression.
#[derive(Clone)]
pub struct SearchFilter {
    expression: SearchFilterExpression,
    filter_by_parameter: OnceLock<Zeroizing<String>>,
    depth: u8,
    nodes: u16,
}

/// Typed value for an exact-match filter clause.
#[derive(Clone, PartialEq)]
pub enum FilterValue {
    /// Exact string match.
    Text(TextFilterValue),
    /// Boolean match.
    Bool(bool),
    /// 64-bit integer match.
    Int64(i64),
    /// 64-bit floating point match.
    Float(FiniteFilterFloat),
}

impl TextFilterValue {
    /// Parses a string value for use in a Typesense filter.
    pub fn parse(raw: impl Into<String>) -> TypesenseResult<Self> {
        Self::parse_impl(raw)
    }
}

const _: fn(f64) -> TypesenseResult<FiniteFilterFloat> = FiniteFilterFloat::new;

impl FiniteFilterFloat {
    /// Returns the finite value.
    pub const fn get(self) -> f64 {
        self.0
    }
}

const _: fn(&SearchFilter) -> &str = SearchFilter::to_filter_by_parameter;

const _: fn(&SearchFilter) -> bool = SearchFilter::has_cached_filter_by_parameter;

const _: fn(SearchFieldName, FilterValue) -> SearchFilter = SearchFilter::exact;

const _: fn(SearchFieldName, FilterValue) -> SearchFilter = SearchFilter::not_exact;

const _: fn(&SearchFieldName, &[TextFilterValue]) -> TypesenseResult<SearchFilter> =
    SearchFilter::exact_text_in;

const _: fn(&SearchFieldName, &[TextFilterValue]) -> TypesenseResult<SearchFilter> =
    SearchFilter::exact_text_not_in;

const _: fn(SearchFieldName, i64) -> SearchFilter = SearchFilter::greater_than_or_equal;

const _: fn(SearchFieldName, i64) -> SearchFilter = SearchFilter::less_than;

const _: fn(SearchFieldName, i64) -> SearchFilter = SearchFilter::less_than_or_equal;

type SearchFilterWithinRadiusMetersSignature =
    fn(SearchFieldName, f64, f64, u32) -> TypesenseResult<SearchFilter>;
const _: SearchFilterWithinRadiusMetersSignature = SearchFilter::within_radius_meters;

const _: fn(SearchFilter, SearchFilter) -> TypesenseResult<SearchFilter> = SearchFilter::and;

const _: fn(SearchFilter, SearchFilter) -> TypesenseResult<SearchFilter> = SearchFilter::or;

impl SearchFilter {
    /// Maximum number of literals in one exact text-list predicate.
    pub const MAX_TEXT_LIST_VALUES: usize = TextListClause::MAX_VALUES;

    /// Maximum byte length of one exact text-list clause before transport encoding.
    pub const MAX_TEXT_LIST_BYTES: usize = TextListClause::MAX_BYTES;
}
