// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme.platform.http.v1.HealthKind. Do not edit.

/// The lowercase enum values are the published JSON spellings.
/// Identifies which health surface produced the response.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HealthCheckKind {
    /// Process liveness probe.
    Liveness,
    /// Traffic-readiness probe.
    Readiness,
}

impl HealthCheckKind {
    pub(super) const fn wire_kind(self) -> wire::HealthKind {
        match self {
            Self::Liveness => wire::HealthKind::Liveness,
            Self::Readiness => wire::HealthKind::Readiness,
        }
    }
}

impl serde::Serialize for HealthCheckKind {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serde::Serialize::serialize(&self.wire_kind(), serializer)
    }
}
