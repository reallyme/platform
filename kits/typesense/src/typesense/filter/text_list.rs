// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Validated wire encoding for exact string-list predicates.

use zeroize::Zeroizing;

use super::TextFilterValue;
use crate::typesense::{SearchFieldName, TypesenseError, TypesenseRequestReason, TypesenseResult};

#[derive(Clone)]
pub(super) struct TextListClause(Zeroizing<String>);

impl PartialEq for TextListClause {
    fn eq(&self, other: &Self) -> bool {
        self.0.as_str() == other.0.as_str()
    }
}

#[derive(Clone, Copy)]
pub(super) enum TextListComparison {
    In,
    NotIn,
}

impl TextListComparison {
    fn prefix(self) -> &'static str {
        match self {
            Self::In => ":=[",
            Self::NotIn => ":!=[",
        }
    }
}

impl TextListClause {
    pub(super) const MAX_VALUES: usize = 128;
    // Leave room for all 128 maximum-length text literals and the clause syntax.
    pub(super) const MAX_BYTES: usize = 33 * 1024;

    pub(super) fn new(
        field: &SearchFieldName,
        comparison: TextListComparison,
        values: &[TextFilterValue],
    ) -> TypesenseResult<Self> {
        if values.is_empty() || values.len() > Self::MAX_VALUES {
            return Err(invalid_filter_value());
        }

        let prefix = comparison.prefix();
        // Charge all comma separators and the closing bracket before appending literals.
        let overhead = field
            .as_str()
            .len()
            .checked_add(prefix.len())
            .and_then(|size| size.checked_add(values.len()))
            .ok_or_else(invalid_filter_value)?;
        let length = values.iter().try_fold(overhead, |size, value| {
            let raw = value.0.as_str();
            if !is_exact_list_literal(raw) {
                return Err(invalid_filter_value());
            }
            size.checked_add(raw.len())
                .and_then(|size| size.checked_add(2))
                .filter(|&size| size <= Self::MAX_BYTES)
                .ok_or_else(invalid_filter_value)
        })?;

        let mut clause = Zeroizing::new(String::with_capacity(length));
        clause.push_str(field.as_str());
        clause.push_str(prefix);
        for (index, value) in values.iter().enumerate() {
            if index != 0 {
                clause.push(',');
            }
            value.append_typesense_literal(&mut clause);
        }
        clause.push(']');
        Ok(Self(clause))
    }

    pub(super) fn append_to(&self, output: &mut String) {
        output.push_str(self.0.as_str());
    }
}

fn is_exact_list_literal(raw: &str) -> bool {
    // Typesense removes backticks and trims list elements before applying
    // wildcard and phrase syntax. A terminal backslash escapes the closing
    // backtick in the list splitter. Reject values it would reinterpret.
    raw == raw.trim_matches(' ')
        && !raw.ends_with(['*', '\\'])
        && !(raw.len() > 1 && raw.starts_with('"') && raw.ends_with('"'))
}

fn invalid_filter_value() -> TypesenseError {
    TypesenseError::InvalidRequest {
        reason: TypesenseRequestReason::InvalidFilterValue,
    }
}
