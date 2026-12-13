// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use super::error::AppContractError;
use crate::app_contract as wire;

impl From<crate::AppErrorCategory> for wire::AppErrorCategory {
    fn from(value: crate::AppErrorCategory) -> Self {
        match value {
            crate::AppErrorCategory::InvalidRequest => Self::InvalidRequest,
            crate::AppErrorCategory::Unauthenticated => Self::Unauthenticated,
            crate::AppErrorCategory::PermissionDenied => Self::PermissionDenied,
            crate::AppErrorCategory::NotFound => Self::NotFound,
            crate::AppErrorCategory::Conflict => Self::Conflict,
            crate::AppErrorCategory::ResourceExhausted => Self::ResourceExhausted,
            crate::AppErrorCategory::Unavailable => Self::Unavailable,
            crate::AppErrorCategory::DeadlineExceeded => Self::DeadlineExceeded,
            crate::AppErrorCategory::Internal => Self::Internal,
        }
    }
}

impl TryFrom<wire::AppErrorCategory> for crate::AppErrorCategory {
    type Error = AppContractError;
    fn try_from(value: wire::AppErrorCategory) -> Result<Self, Self::Error> {
        match value {
            wire::AppErrorCategory::InvalidRequest => Ok(Self::InvalidRequest),
            wire::AppErrorCategory::Unauthenticated => Ok(Self::Unauthenticated),
            wire::AppErrorCategory::PermissionDenied => Ok(Self::PermissionDenied),
            wire::AppErrorCategory::NotFound => Ok(Self::NotFound),
            wire::AppErrorCategory::Conflict => Ok(Self::Conflict),
            wire::AppErrorCategory::ResourceExhausted => Ok(Self::ResourceExhausted),
            wire::AppErrorCategory::Unavailable => Ok(Self::Unavailable),
            wire::AppErrorCategory::DeadlineExceeded => Ok(Self::DeadlineExceeded),
            wire::AppErrorCategory::Internal => Ok(Self::Internal),
            wire::AppErrorCategory::AppErrorCategoryUnspecified => {
                Err(AppContractError::invalid_enum())
            }
        }
    }
}

impl From<crate::AppErrorRetryDisposition> for wire::AppErrorRetryDisposition {
    fn from(value: crate::AppErrorRetryDisposition) -> Self {
        match value {
            crate::AppErrorRetryDisposition::NotRetryable => Self::NotRetryable,
            crate::AppErrorRetryDisposition::Retryable => Self::Retryable,
        }
    }
}

impl TryFrom<wire::AppErrorRetryDisposition> for crate::AppErrorRetryDisposition {
    type Error = AppContractError;
    fn try_from(value: wire::AppErrorRetryDisposition) -> Result<Self, Self::Error> {
        match value {
            wire::AppErrorRetryDisposition::NotRetryable => Ok(Self::NotRetryable),
            wire::AppErrorRetryDisposition::Retryable => Ok(Self::Retryable),
            wire::AppErrorRetryDisposition::AppErrorRetryDispositionUnspecified => {
                Err(AppContractError::invalid_enum())
            }
        }
    }
}

impl From<crate::AppAdapterKind> for wire::AppAdapterKind {
    fn from(value: crate::AppAdapterKind) -> Self {
        match value {
            crate::AppAdapterKind::Core => Self::Core,
            crate::AppAdapterKind::Http => Self::Http,
            crate::AppAdapterKind::Grpc => Self::Grpc,
            crate::AppAdapterKind::ConnectRpc => Self::ConnectRpc,
            crate::AppAdapterKind::Server => Self::Server,
            crate::AppAdapterKind::Worker => Self::Worker,
        }
    }
}

impl TryFrom<wire::AppAdapterKind> for crate::AppAdapterKind {
    type Error = AppContractError;
    fn try_from(value: wire::AppAdapterKind) -> Result<Self, Self::Error> {
        match value {
            wire::AppAdapterKind::Core => Ok(Self::Core),
            wire::AppAdapterKind::Http => Ok(Self::Http),
            wire::AppAdapterKind::Grpc => Ok(Self::Grpc),
            wire::AppAdapterKind::ConnectRpc => Ok(Self::ConnectRpc),
            wire::AppAdapterKind::Server => Ok(Self::Server),
            wire::AppAdapterKind::Worker => Ok(Self::Worker),
            wire::AppAdapterKind::AppAdapterKindUnspecified => {
                Err(AppContractError::invalid_enum())
            }
        }
    }
}

impl From<crate::AppHealthStatus> for wire::AppHealthStatus {
    fn from(value: crate::AppHealthStatus) -> Self {
        match value {
            crate::AppHealthStatus::Ready => Self::Ready,
            crate::AppHealthStatus::NotReady => Self::NotReady,
            crate::AppHealthStatus::Unknown => Self::Unknown,
        }
    }
}

impl TryFrom<wire::AppHealthStatus> for crate::AppHealthStatus {
    type Error = AppContractError;
    fn try_from(value: wire::AppHealthStatus) -> Result<Self, Self::Error> {
        match value {
            wire::AppHealthStatus::Ready => Ok(Self::Ready),
            wire::AppHealthStatus::NotReady => Ok(Self::NotReady),
            wire::AppHealthStatus::Unknown => Ok(Self::Unknown),
            wire::AppHealthStatus::AppHealthStatusUnspecified => {
                Err(AppContractError::invalid_enum())
            }
        }
    }
}

impl From<crate::AppConfigFormat> for wire::AppConfigFormat {
    fn from(value: crate::AppConfigFormat) -> Self {
        match value {
            crate::AppConfigFormat::Jsonc => Self::Jsonc,
            crate::AppConfigFormat::Environment => Self::Environment,
            crate::AppConfigFormat::HostObject => Self::HostObject,
        }
    }
}

impl TryFrom<wire::AppConfigFormat> for crate::AppConfigFormat {
    type Error = AppContractError;
    fn try_from(value: wire::AppConfigFormat) -> Result<Self, Self::Error> {
        match value {
            wire::AppConfigFormat::Jsonc => Ok(Self::Jsonc),
            wire::AppConfigFormat::Environment => Ok(Self::Environment),
            wire::AppConfigFormat::HostObject => Ok(Self::HostObject),
            wire::AppConfigFormat::AppConfigFormatUnspecified => {
                Err(AppContractError::invalid_enum())
            }
        }
    }
}
