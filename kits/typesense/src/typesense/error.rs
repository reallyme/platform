// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Typed error model for Typesense operations.

use reqwest::StatusCode;
use thiserror::Error;

include!("../generated/native/sdk_typesense_error.rs");

impl TypesenseError {
    /// Returns the broad failure category for logging and metrics.
    #[must_use]
    pub const fn category(&self) -> TypesenseErrorCategory {
        match self {
            Self::InvalidRequest { .. } => TypesenseErrorCategory::InvalidRequest,
            Self::Upstream { .. } => TypesenseErrorCategory::Upstream,
            Self::Transport { .. } => TypesenseErrorCategory::Transport,
        }
    }
}

/// Maps a non-success Typesense status into a typed error.
#[must_use]
pub fn map_status(status: StatusCode) -> TypesenseError {
    let reason = match status {
        StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => {
            TypesenseUpstreamReason::AuthorizationFailed
        }
        StatusCode::NOT_FOUND => TypesenseUpstreamReason::CollectionUnavailable,
        StatusCode::CONFLICT => TypesenseUpstreamReason::Conflict,
        StatusCode::TOO_MANY_REQUESTS => TypesenseUpstreamReason::RateLimited,
        StatusCode::BAD_GATEWAY | StatusCode::SERVICE_UNAVAILABLE | StatusCode::GATEWAY_TIMEOUT => {
            TypesenseUpstreamReason::ServiceUnavailable
        }
        _ => TypesenseUpstreamReason::UnexpectedStatus,
    };

    TypesenseError::Upstream { reason, status }
}
