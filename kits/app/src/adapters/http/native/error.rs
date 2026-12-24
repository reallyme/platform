// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Typed failures for bounded HTTPS exchanges.

use thiserror::Error;

include!("../../../generated/native/sdk_adapters_http_native_error.rs");

impl HttpsTransportError {
    pub(super) const fn local(reason: HttpsTransportErrorReason) -> Self {
        Self {
            reason,
            dispatch_outcome: HttpsDispatchOutcome::NotDispatched,
        }
    }

    pub(super) const fn dispatched(reason: HttpsTransportErrorReason) -> Self {
        Self {
            reason,
            dispatch_outcome: HttpsDispatchOutcome::RemoteOutcomeUnknown,
        }
    }

    /// Returns the stable, content-free failure classification.
    #[must_use]
    pub const fn reason(&self) -> HttpsTransportErrorReason {
        self.reason
    }

    /// Returns whether the peer may have observed the request.
    #[must_use]
    pub const fn dispatch_outcome(&self) -> HttpsDispatchOutcome {
        self.dispatch_outcome
    }
}
