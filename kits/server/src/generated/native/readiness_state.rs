// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme.platform.http.v1.ReadinessState. Do not edit.

/// Typed readiness state used to decide whether a service should receive new
/// traffic.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReadinessState {
    /// The service is ready to receive traffic.
    Ready,
    /// The service should not receive traffic.
    NotReady,
}

impl ReadinessState {
    pub(super) const fn wire_state(self) -> wire::ReadinessState {
        match self {
            Self::Ready => wire::ReadinessState::Ready,
            Self::NotReady => wire::ReadinessState::NotReady,
        }
    }
}

impl serde::Serialize for ReadinessState {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serde::Serialize::serialize(&self.wire_state(), serializer)
    }
}
