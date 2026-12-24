// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme.platform.http.v1.HealthResponse. Do not edit.

/// Validated native view of `HealthResponse`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HealthResponse {
    /// Kind.
    pub kind: HealthCheckKind,
    /// Status.
    pub status: HealthStatus,
    /// Liveness.
    pub liveness: Option<LivenessState>,
    /// Readiness.
    pub readiness: Option<ReadinessState>,
}

impl HealthResponse {
    fn wire_message(&self) -> wire::HealthResponse {
        wire::HealthResponse {
            kind: self.kind.wire_kind().into(),
            status: self.status.wire_status().into(),
            liveness: self.liveness.map(|state| state.wire_state().into()),
            readiness: self.readiness.map(|state| state.wire_state().into()),
            ..Default::default()
        }
    }
}

impl serde::Serialize for HealthResponse {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serde::Serialize::serialize(&self.wire_message(), serializer)
    }
}
