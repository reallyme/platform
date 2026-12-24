// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Typed FoundationDB infrastructure errors.

use std::num::NonZeroUsize;

use thiserror::Error;

use crate::fdb::tenant_name::FoundationDbTenantName;

include!("../generated/native/sdk_fdb_error.rs");

/// Validates a non-zero page size and returns it as a typed value.
pub fn non_zero_page_size(value: usize) -> FdbResult<NonZeroUsize> {
    NonZeroUsize::new(value).ok_or(FdbError::Query {
        reason: FdbQueryErrorReason::InvalidPageSize,
    })
}
