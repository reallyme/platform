// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

include!("../generated/native/app_health_status.rs");

include!("../generated/native/app_health_contribution.rs");

include!("../generated/native/sdk_health_contribution.rs");

impl AppHealthContribution {
    /// Constructs a health contribution.
    pub const fn new(status: AppHealthStatus) -> Self {
        Self { status }
    }

    /// Constructs a ready contribution.
    pub const fn ready() -> Self {
        Self::new(AppHealthStatus::Ready)
    }

    /// Constructs a not-ready contribution.
    pub const fn not_ready() -> Self {
        Self::new(AppHealthStatus::NotReady)
    }

    /// Returns the app health contribution status.
    pub const fn status(self) -> AppHealthStatus {
        self.status
    }
}

/// Returns a ready app health contribution.
///
/// Many apps have no app-local readiness contribution beyond successful
/// startup. This helper keeps that default explicit and shared without giving
/// app-kit ownership of process readiness.
pub const fn ready_app_health_contribution() -> AppHealthContribution {
    AppHealthContribution::ready()
}
