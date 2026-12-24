// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/typesense_sdk_typesense_pagination.proto. Do not edit.

/// One-based Typesense page number.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PageNumber(u32);

/// Bounded per-page result count.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PageSize(u8);

const _: fn(u32) -> TypesenseResult<PageNumber> = PageNumber::parse;

impl PageNumber {
    /// First page.
    pub const FIRST: Self = Self(1);

    /// Returns the page number.
    #[must_use]
    pub const fn get(self) -> u32 {
        self.0
    }
}

const _: fn(u8, u8) -> TypesenseResult<PageSize> = PageSize::parse;

impl PageSize {
    /// Maximum page size for search-as-you-type usage.
    pub const MAX_SEARCH_AS_YOU_TYPE: u8 = 10;

    /// Returns the page size.
    #[must_use]
    pub const fn get(self) -> u8 {
        self.0
    }
}
