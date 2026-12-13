// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Typed filter expression builders.

use crate::typesense::{
    SearchFieldName, TypesenseError, TypesenseRequestReason, error::TypesenseResult,
};

use std::sync::OnceLock;
use zeroize::{ZeroizeOnDrop, Zeroizing};

mod text_list;
use text_list::{TextListClause, TextListComparison};

const MIN_GEO_RADIUS_METERS: u32 = 1;
const MAX_GEO_RADIUS_METERS: u32 = 10_000_000;
const MAX_FILTER_DEPTH: u8 = 16;
const MAX_FILTER_NODES: u16 = 64;
const MAX_TEXT_FILTER_BYTES: usize = 256;

/// Validated string literal for filter expressions.
#[derive(Clone)]
pub struct TextFilterValue(Zeroizing<String>);

impl PartialEq for TextFilterValue {
    fn eq(&self, other: &Self) -> bool {
        self.0.as_str() == other.0.as_str()
    }
}

impl Eq for TextFilterValue {}

impl ZeroizeOnDrop for TextFilterValue {}

impl TextFilterValue {
    /// Parses a string value for use in a Typesense filter.
    pub fn parse(raw: impl Into<String>) -> TypesenseResult<Self> {
        let value = Zeroizing::new(raw.into());

        if value.is_empty()
            || value.len() > MAX_TEXT_FILTER_BYTES
            || value
                .chars()
                .any(|character| character == '`' || character.is_control())
        {
            return Err(TypesenseError::InvalidRequest {
                reason: TypesenseRequestReason::InvalidFilterValue,
            });
        }

        Ok(Self(value))
    }

    fn append_typesense_literal(&self, output: &mut String) {
        output.push('`');
        output.push_str(&self.0);
        output.push('`');
    }
}

/// Finite floating-point value allowed in a filter expression.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FiniteFilterFloat(f64);

impl FiniteFilterFloat {
    /// Rejects NaN and infinities before they reach the wire expression.
    pub fn new(value: f64) -> TypesenseResult<Self> {
        if !value.is_finite() {
            return Err(TypesenseError::InvalidRequest {
                reason: TypesenseRequestReason::InvalidFilterValue,
            });
        }
        Ok(Self(value))
    }

    /// Returns the finite value.
    pub const fn get(self) -> f64 {
        self.0
    }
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

impl FilterValue {
    fn append_typesense_exact_clause(&self, output: &mut String) {
        match self {
            Self::Text(value) => {
                output.push_str(":=");
                value.append_typesense_literal(output);
            }
            Self::Bool(value) => {
                output.push(':');
                output.push_str(if *value { "true" } else { "false" });
            }
            Self::Int64(value) => {
                output.push(':');
                output.push_str(&value.to_string());
            }
            Self::Float(value) => {
                output.push(':');
                output.push_str(&value.get().to_string());
            }
        }
    }
}

#[derive(Clone, PartialEq)]
enum SearchFilterExpression {
    Exact {
        field: SearchFieldName,
        value: FilterValue,
    },
    NotExact {
        field: SearchFieldName,
        value: FilterValue,
    },
    TextList(TextListClause),
    Range {
        field: SearchFieldName,
        comparison: RangeComparison,
        value: i64,
    },
    GeoRadius {
        field: SearchFieldName,
        latitude: f64,
        longitude: f64,
        radius_meters: u32,
    },
    And {
        left: Box<SearchFilter>,
        right: Box<SearchFilter>,
    },
    Or {
        left: Box<SearchFilter>,
        right: Box<SearchFilter>,
    },
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum RangeComparison {
    GreaterThanOrEqual,
    LessThan,
    LessThanOrEqual,
}

/// Prevalidated Typesense filter expression.
#[derive(Clone)]
pub struct SearchFilter {
    expression: SearchFilterExpression,
    filter_by_parameter: OnceLock<Zeroizing<String>>,
    depth: u8,
    nodes: u16,
}

impl PartialEq for SearchFilter {
    fn eq(&self, other: &Self) -> bool {
        self.expression == other.expression
    }
}

impl Eq for SearchFilter {}

impl SearchFilter {
    fn new(expression: SearchFilterExpression) -> Self {
        Self {
            expression,
            filter_by_parameter: OnceLock::new(),
            depth: 1,
            nodes: 1,
        }
    }

    fn write_expression(expression: &SearchFilterExpression, output: &mut String) {
        match expression {
            SearchFilterExpression::Exact { field, value } => {
                output.push_str(field.as_str());
                value.append_typesense_exact_clause(output);
            }
            SearchFilterExpression::NotExact { field, value } => {
                output.push_str(field.as_str());
                output.push_str(":!=");
                match value {
                    FilterValue::Text(value) => value.append_typesense_literal(output),
                    FilterValue::Bool(value) => {
                        output.push_str(if *value { "true" } else { "false" });
                    }
                    FilterValue::Int64(value) => output.push_str(&value.to_string()),
                    FilterValue::Float(value) => output.push_str(&value.get().to_string()),
                }
            }
            SearchFilterExpression::TextList(clause) => clause.append_to(output),
            SearchFilterExpression::Range {
                field,
                comparison,
                value,
            } => {
                output.push_str(field.as_str());
                output.push(':');
                output.push_str(match comparison {
                    RangeComparison::GreaterThanOrEqual => ">=",
                    RangeComparison::LessThan => "<",
                    RangeComparison::LessThanOrEqual => "<=",
                });
                output.push_str(&value.to_string());
            }
            SearchFilterExpression::GeoRadius {
                field,
                latitude,
                longitude,
                radius_meters,
            } => {
                output.push_str(field.as_str());
                output.push_str(":(");
                output.push_str(&latitude.to_string());
                output.push(',');
                output.push_str(&longitude.to_string());
                output.push(',');
                // Typesense documents kilometres as the portable radius unit.
                // Keeping metres in the public constructor avoids unit mistakes
                // at call sites while preserving sub-kilometre precision.
                output.push_str(&(f64::from(*radius_meters) / 1_000.0).to_string());
                output.push_str(" km)");
            }
            SearchFilterExpression::And { left, right } => {
                output.push('(');
                Self::write_expression(&left.expression, output);
                output.push_str(") && (");
                Self::write_expression(&right.expression, output);
                output.push(')');
            }
            SearchFilterExpression::Or { left, right } => {
                output.push('(');
                Self::write_expression(&left.expression, output);
                output.push_str(") || (");
                Self::write_expression(&right.expression, output);
                output.push(')');
            }
        }
    }

    fn append_to_string(&self, output: &mut String) {
        Self::write_expression(&self.expression, output)
    }

    /// Returns the Typesense wire value.
    pub fn to_filter_by_parameter(&self) -> &str {
        self.filter_by_parameter
            .get_or_init(|| {
                let mut filter_by_parameter = Zeroizing::new(String::new());
                self.append_to_string(&mut filter_by_parameter);

                filter_by_parameter
            })
            .as_str()
    }

    /// Returns true when filter cache has already been emitted.
    #[must_use]
    pub fn has_cached_filter_by_parameter(&self) -> bool {
        self.filter_by_parameter.get().is_some()
    }
}

impl SearchFilter {
    /// Maximum number of literals in one exact text-list predicate.
    pub const MAX_TEXT_LIST_VALUES: usize = TextListClause::MAX_VALUES;

    /// Maximum byte length of one exact text-list clause before transport encoding.
    pub const MAX_TEXT_LIST_BYTES: usize = TextListClause::MAX_BYTES;

    /// Creates an exact-match filter clause from typed inputs.
    #[must_use]
    pub fn exact(field: SearchFieldName, value: FilterValue) -> Self {
        Self::new(SearchFilterExpression::Exact { field, value })
    }

    /// Creates an exact inequality clause from typed inputs.
    #[must_use]
    pub fn not_exact(field: SearchFieldName, value: FilterValue) -> Self {
        Self::new(SearchFilterExpression::NotExact { field, value })
    }

    /// Matches any of the listed values with Typesense's exact string operator.
    ///
    /// A non-empty list contributes one node to the Boolean expression. Use
    /// the multi-search JSON body for filters that exceed the GET query limit.
    ///
    /// Typesense's list parser reinterprets surrounding ASCII spaces, a trailing
    /// wildcard or backslash, and fully double-quoted phrases. Such values return
    /// [TypesenseRequestReason::InvalidFilterValue].
    pub fn exact_text_in(
        field: &SearchFieldName,
        values: &[TextFilterValue],
    ) -> TypesenseResult<Self> {
        let clause = TextListClause::new(field, TextListComparison::In, values)?;
        Ok(Self::new(SearchFilterExpression::TextList(clause)))
    }

    /// Excludes documents matching any of the listed values exactly.
    ///
    /// Uses the same literal and size checks as [Self::exact_text_in].
    pub fn exact_text_not_in(
        field: &SearchFieldName,
        values: &[TextFilterValue],
    ) -> TypesenseResult<Self> {
        let clause = TextListClause::new(field, TextListComparison::NotIn, values)?;
        Ok(Self::new(SearchFilterExpression::TextList(clause)))
    }

    /// Creates an inclusive lower bound for a signed integer field.
    #[must_use]
    pub fn greater_than_or_equal(field: SearchFieldName, value: i64) -> Self {
        Self::new(SearchFilterExpression::Range {
            field,
            comparison: RangeComparison::GreaterThanOrEqual,
            value,
        })
    }

    /// Creates an exclusive upper bound for a signed integer field.
    #[must_use]
    pub fn less_than(field: SearchFieldName, value: i64) -> Self {
        Self::new(SearchFilterExpression::Range {
            field,
            comparison: RangeComparison::LessThan,
            value,
        })
    }

    /// Creates an inclusive upper bound for a signed integer field.
    #[must_use]
    pub fn less_than_or_equal(field: SearchFieldName, value: i64) -> Self {
        Self::new(SearchFilterExpression::Range {
            field,
            comparison: RangeComparison::LessThanOrEqual,
            value,
        })
    }

    /// Creates a bounded geospatial radius clause.
    pub fn within_radius_meters(
        field: SearchFieldName,
        latitude: f64,
        longitude: f64,
        radius_meters: u32,
    ) -> TypesenseResult<Self> {
        if !latitude.is_finite()
            || !longitude.is_finite()
            || !(-90.0..=90.0).contains(&latitude)
            || !(-180.0..=180.0).contains(&longitude)
            || !(MIN_GEO_RADIUS_METERS..=MAX_GEO_RADIUS_METERS).contains(&radius_meters)
        {
            return Err(TypesenseError::InvalidRequest {
                reason: TypesenseRequestReason::InvalidFilterValue,
            });
        }
        Ok(Self::new(SearchFilterExpression::GeoRadius {
            field,
            latitude,
            longitude,
            radius_meters,
        }))
    }

    /// Combines two filters with `&&` under the depth and size bounds.
    pub fn and(self, other: Self) -> TypesenseResult<Self> {
        let (depth, nodes) = self.combined_bounds(&other)?;
        Ok(Self {
            expression: SearchFilterExpression::And {
                left: Box::new(self),
                right: Box::new(other),
            },
            filter_by_parameter: OnceLock::new(),
            depth,
            nodes,
        })
    }

    /// Combines two filters with `||` under the depth and size bounds.
    pub fn or(self, other: Self) -> TypesenseResult<Self> {
        let (depth, nodes) = self.combined_bounds(&other)?;
        Ok(Self {
            expression: SearchFilterExpression::Or {
                left: Box::new(self),
                right: Box::new(other),
            },
            filter_by_parameter: OnceLock::new(),
            depth,
            nodes,
        })
    }

    fn combined_bounds(&self, other: &Self) -> TypesenseResult<(u8, u16)> {
        let depth = self.depth.max(other.depth).checked_add(1);
        let nodes = self
            .nodes
            .checked_add(other.nodes)
            .and_then(|total| total.checked_add(1));
        match (depth, nodes) {
            (Some(depth), Some(nodes))
                if depth <= MAX_FILTER_DEPTH && nodes <= MAX_FILTER_NODES =>
            {
                Ok((depth, nodes))
            }
            _ => Err(TypesenseError::InvalidRequest {
                reason: TypesenseRequestReason::InvalidFilterValue,
            }),
        }
    }
}

#[cfg(test)]
#[path = "filter_tests.rs"]
mod tests;
