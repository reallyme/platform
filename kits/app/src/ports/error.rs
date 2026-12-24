// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use thiserror::Error;

include!("../generated/native/sdk_ports_error.rs");

impl AppPortError {
    /// Returns the low-cardinality metric label for this port error.
    pub const fn as_metric_label(self) -> &'static str {
        match self {
            Self::Unconfigured => "unconfigured",
            Self::Timeout => "timeout",
            Self::Unavailable => "unavailable",
            Self::ProtocolViolation => "protocol_violation",
            Self::NotImplemented => "not_implemented",
        }
    }
}

#[cfg(test)]
#[path = "error_tests.rs"]
mod tests;
