// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/typesense_sdk_typesense_sort.proto. Do not edit.

/// Sortable field name.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct SortField(SearchFieldName);

/// One sort clause.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SortOrder {
    field: SortField,
    direction: SortDirection,
    query_value: String,
}

/// Bounded list of sort orders.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SortBy {
    orders: Vec<SortOrder>,
    query_value: String,
}

/// Sort direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortDirection {
    /// Ascending order.
    Asc,
    /// Descending order.
    Desc,
}

impl SortDirection {
    /// Returns the Typesense wire value.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Asc => "asc",
            Self::Desc => "desc",
        }
    }
}

const _: fn(SearchFieldName) -> SortField = SortField::from_search_field;

const _: fn(&SortField) -> &str = SortField::as_str;

impl SortField {
    /// Parses a sortable field name.
    pub fn parse(raw: impl Into<String>) -> TypesenseResult<Self> {
        Self::parse_impl(raw)
    }
}

const _: fn(SortField, SortDirection) -> SortOrder = SortOrder::new;

const _: fn(&SortOrder) -> &str = SortOrder::to_query_value;

const _: fn(Vec<SortOrder>) -> TypesenseResult<SortBy> = SortBy::new;

const _: fn(&SortBy) -> &str = SortBy::to_query_value;

impl SortBy {
    /// Maximum number of sort orders supported by Typesense.
    pub const MAX_ORDERS: usize = MAX_SORT_ORDERS;

    /// Returns the validated orders in this sort expression.
    #[must_use]
    pub fn orders(&self) -> &[SortOrder] {
        &self.orders
    }
}
