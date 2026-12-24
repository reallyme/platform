// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::net::SocketAddr;

use reallyme_app_kit::{AppConfigDocumentErrorReason, AppKitErrorReason, AppKitField};
use thiserror::Error;

use crate::observability::ObservabilityError;
use crate::shutdown::ShutdownError;
use crate::startup::StartupError;
use crate::startup::TaskName;
use crate::task::TaskExecutionErrorKind;

include!("../generated/native/sdk_runtime_error.rs");

impl ServerRuntimeError {
    /// Returns the low-cardinality runtime failure kind.
    pub const fn kind(&self) -> ServerRuntimeErrorKind {
        match self {
            Self::Observability { .. } => ServerRuntimeErrorKind::Observability,
            Self::Startup { .. } | Self::StartupBannerWriteFailed => {
                ServerRuntimeErrorKind::Startup
            }
            Self::ListenerBind { .. } => ServerRuntimeErrorKind::ListenerBind,
            Self::StartupCheck { .. } => ServerRuntimeErrorKind::StartupCheck,
            Self::AppComposition { .. } => ServerRuntimeErrorKind::AppComposition,
            Self::ListenerComposition { .. } => ServerRuntimeErrorKind::ListenerComposition,
            Self::AppCleanup { .. } => ServerRuntimeErrorKind::AppCleanup,
            Self::TaskRegistration { .. } => ServerRuntimeErrorKind::TaskRegistration,
            Self::Shutdown { .. } => ServerRuntimeErrorKind::Shutdown,
            Self::MissingRequiredField { .. } => ServerRuntimeErrorKind::MissingRequiredField,
        }
    }

    /// Returns the low-cardinality operational failure source.
    pub const fn operational_source(&self) -> OperationalFailureSource {
        match self {
            Self::Observability { .. }
            | Self::StartupBannerWriteFailed
            | Self::TaskRegistration { .. }
            | Self::Shutdown { .. } => OperationalFailureSource::Runtime,
            Self::Startup { .. }
            | Self::AppComposition { .. }
            | Self::ListenerComposition { .. }
            | Self::MissingRequiredField { .. } => OperationalFailureSource::Configuration,
            Self::ListenerBind { .. } => OperationalFailureSource::Transport,
            Self::StartupCheck { .. } | Self::AppCleanup { .. } => OperationalFailureSource::App,
        }
    }

    /// Returns coarse retry guidance for this runtime failure.
    pub const fn retry_disposition(&self) -> RetryDisposition {
        match self {
            Self::ListenerBind { .. } | Self::Shutdown { .. } => RetryDisposition::Retryable,
            Self::Startup { .. }
            | Self::AppComposition { .. }
            | Self::ListenerComposition { .. }
            | Self::MissingRequiredField { .. } => RetryDisposition::RetryAfterConfigurationChange,
            Self::Observability { .. }
            | Self::StartupBannerWriteFailed
            | Self::StartupCheck { .. }
            | Self::AppCleanup { .. }
            | Self::TaskRegistration { .. } => RetryDisposition::NotRetryable,
        }
    }
}

impl RuntimeListenerBindErrorReason {
    /// Converts a standard I/O error kind into a stable runtime reason.
    pub const fn from_io_error_kind(kind: std::io::ErrorKind) -> Self {
        match kind {
            std::io::ErrorKind::AddrInUse => Self::AddressInUse,
            std::io::ErrorKind::PermissionDenied => Self::PermissionDenied,
            std::io::ErrorKind::AddrNotAvailable => Self::AddressNotAvailable,
            _ => Self::Other,
        }
    }
}

impl From<reallyme_app_kit::AppKitError> for RuntimeAppAdapterError {
    fn from(error: reallyme_app_kit::AppKitError) -> Self {
        Self::AppMetadata {
            field: error.field(),
            reason: error.reason(),
        }
    }
}

impl From<StartupError> for RuntimeAppAdapterError {
    fn from(source: StartupError) -> Self {
        Self::RuntimeRegistration { source }
    }
}

impl From<reallyme_app_kit::AppConfigDocumentError> for RuntimeAppAdapterError {
    fn from(error: reallyme_app_kit::AppConfigDocumentError) -> Self {
        Self::AppConfigDocument {
            reason: error.reason(),
        }
    }
}

impl From<ObservabilityError> for ServerRuntimeError {
    fn from(source: ObservabilityError) -> Self {
        Self::Observability { source }
    }
}

impl From<StartupError> for ServerRuntimeError {
    fn from(source: StartupError) -> Self {
        Self::Startup { source }
    }
}

#[cfg(test)]
#[path = "error_tests.rs"]
mod tests;
