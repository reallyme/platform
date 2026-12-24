// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Pagination types for Typesense requests.

use crate::typesense::{TypesenseError, TypesenseRequestReason, error::TypesenseResult};

include!("../generated/native/sdk_typesense_pagination.rs");

impl PageNumber {
    /// Parses a page number with one-based validation.
    pub fn parse(value: u32) -> TypesenseResult<Self> {
        if value == 0 {
            return Err(TypesenseError::InvalidRequest {
                reason: TypesenseRequestReason::ZeroPageNumber,
            });
        }

        Ok(Self(value))
    }
}

impl PageSize {
    /// Parses a page size with an inclusive upper bound.
    pub fn parse(value: u8, max: u8) -> TypesenseResult<Self> {
        if value == 0 {
            return Err(TypesenseError::InvalidRequest {
                reason: TypesenseRequestReason::ZeroPageSize,
            });
        }

        if value > max {
            return Err(TypesenseError::InvalidRequest {
                reason: TypesenseRequestReason::PageSizeTooLarge,
            });
        }

        Ok(Self(value))
    }
}

#[cfg(test)]
#[path = "pagination_tests.rs"]
mod tests;
