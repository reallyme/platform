// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme.platform.http.v1.HealthStatus. Do not edit.

/// Stable service health status used across transport mappings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HealthStatus {
    /// The service should be treated as serving traffic.
    Serving,
    /// The service should be treated as not serving traffic.
    NotServing,
}

impl HealthStatus {
    pub(super) const fn wire_status(self) -> wire::HealthStatus {
        match self {
            Self::Serving => wire::HealthStatus::Serving,
            Self::NotServing => wire::HealthStatus::NotServing,
        }
    }
}

impl serde::Serialize for HealthStatus {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serde::Serialize::serialize(&self.wire_status(), serializer)
    }
}
