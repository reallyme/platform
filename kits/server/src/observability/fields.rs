// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Stable structured-log field names used across the platform.
//!
//! These constants document the canonical field vocabulary for tracing-based
//! service logs and spans. Tracing macros still require literal field names, so
//! callers should usually prefer the typed helpers in sibling modules such as
//! `logging` and `spans` rather than reusing these constants directly.

include!("../generated/native/sdk_observability_fields.rs");

#[cfg(test)]
#[path = "fields_tests.rs"]
mod tests;
