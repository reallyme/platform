// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Sort models for Typesense requests.

use crate::typesense::{
    SearchFieldName, TypesenseError, TypesenseRequestReason, error::TypesenseResult,
};

const MAX_SORT_ORDERS: usize = 4;

include!("../generated/native/sdk_typesense_sort.rs");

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

impl SortField {
    fn parse_impl(raw: impl Into<String>) -> TypesenseResult<Self> {
        SearchFieldName::parse(raw).map(Self)
    }

    /// Creates a sort field from an already-validated search field.
    #[must_use]
    pub const fn from_search_field(field: SearchFieldName) -> Self {
        Self(field)
    }

    /// Returns the field name.
    #[must_use]
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

impl SortOrder {
    /// Creates a sort order.
    #[must_use]
    pub fn new(field: SortField, direction: SortDirection) -> Self {
        let mut value = String::new();
        value.push_str(field.as_str());
        value.push(':');
        value.push_str(direction.as_str());
        Self {
            field,
            direction,
            query_value: value,
        }
    }

    /// Returns the Typesense `sort_by` clause for this order.
    #[must_use]
    pub fn to_query_value(&self) -> &str {
        self.query_value.as_str()
    }
}

impl SortBy {
    /// Creates a non-empty bounded sort clause.
    pub fn new(orders: Vec<SortOrder>) -> TypesenseResult<Self> {
        if orders.is_empty() {
            return Err(TypesenseError::InvalidRequest {
                reason: TypesenseRequestReason::EmptySortOrders,
            });
        }

        if orders.len() > Self::MAX_ORDERS {
            return Err(TypesenseError::InvalidRequest {
                reason: TypesenseRequestReason::TooManySortOrders,
            });
        }

        let query_value = orders
            .iter()
            .map(SortOrder::to_query_value)
            .collect::<Vec<_>>()
            .join(",");

        Ok(Self {
            orders,
            query_value,
        })
    }

    /// Returns the Typesense `sort_by` parameter value.
    #[must_use]
    pub fn to_query_value(&self) -> &str {
        self.query_value.as_str()
    }
}

#[cfg(test)]
#[path = "sort_tests.rs"]
mod tests;
