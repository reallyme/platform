// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme.platform.http.v1.LivenessState. Do not edit.

/// Liveness state reported by the process.
///
/// The foundational server kit keeps liveness intentionally simple: if the
/// process is still able to respond, it is live. Liveness must not depend on
/// downstream services or external systems because it answers whether the
/// process itself should be restarted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LivenessState {
    /// The process is live.
    Live,
}

impl LivenessState {
    pub(super) const fn wire_state(self) -> wire::LivenessState {
        match self {
            Self::Live => wire::LivenessState::Live,
        }
    }
}

impl serde::Serialize for LivenessState {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serde::Serialize::serialize(&self.wire_state(), serializer)
    }
}
