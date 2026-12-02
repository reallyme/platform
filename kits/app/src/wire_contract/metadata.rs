// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use super::error::AppContractError;
use crate::app_contract as wire;
use crate::{
    AppConfigSource, AppDependency, AppErrorCode, AppErrorContract, AppHealthContribution,
    AppMetadata, AppName, AppRegistration, AppVersion,
};

impl From<AppMetadata> for wire::AppMetadata {
    fn from(value: AppMetadata) -> Self {
        Self {
            name: value.name().as_str().to_owned(),
            version: value.version().as_str().to_owned(),
            ..Default::default()
        }
    }
}
impl TryFrom<wire::AppMetadata> for AppMetadata {
    type Error = AppContractError;
    fn try_from(value: wire::AppMetadata) -> Result<Self, Self::Error> {
        Ok(Self::new(
            AppName::new(value.name)?,
            AppVersion::new(value.version)?,
        ))
    }
}

impl From<AppDependency> for wire::AppDependency {
    fn from(value: AppDependency) -> Self {
        Self {
            app_name: value.app_name().as_str().to_owned(),
            ..Default::default()
        }
    }
}
impl TryFrom<wire::AppDependency> for AppDependency {
    type Error = AppContractError;
    fn try_from(value: wire::AppDependency) -> Result<Self, Self::Error> {
        Ok(Self::new(AppName::new(value.app_name)?))
    }
}

impl From<AppConfigSource> for wire::AppConfigSource {
    fn from(value: AppConfigSource) -> Self {
        Self {
            format: wire::AppConfigFormat::from(value.format()).into(),
            name: value.name().to_owned(),
            ..Default::default()
        }
    }
}
impl TryFrom<wire::AppConfigSource> for AppConfigSource {
    type Error = AppContractError;
    fn try_from(value: wire::AppConfigSource) -> Result<Self, Self::Error> {
        Ok(Self::new(
            value
                .format
                .as_known()
                .ok_or_else(AppContractError::invalid_enum)?
                .try_into()?,
            value.name,
        )?)
    }
}

impl From<AppErrorContract> for wire::AppErrorContract {
    fn from(value: AppErrorContract) -> Self {
        Self {
            code: value.code().as_str().to_owned(),
            category: wire::AppErrorCategory::from(value.category()).into(),
            retry: wire::AppErrorRetryDisposition::from(value.retry()).into(),
            ..Default::default()
        }
    }
}
impl TryFrom<wire::AppErrorContract> for AppErrorContract {
    type Error = AppContractError;
    fn try_from(value: wire::AppErrorContract) -> Result<Self, Self::Error> {
        Ok(Self::new(
            AppErrorCode::new(value.code)?,
            value
                .category
                .as_known()
                .ok_or_else(AppContractError::invalid_enum)?
                .try_into()?,
            value
                .retry
                .as_known()
                .ok_or_else(AppContractError::invalid_enum)?
                .try_into()?,
        ))
    }
}

impl From<AppHealthContribution> for wire::AppHealthContribution {
    fn from(value: AppHealthContribution) -> Self {
        Self {
            status: wire::AppHealthStatus::from(value.status()).into(),
            ..Default::default()
        }
    }
}
impl TryFrom<wire::AppHealthContribution> for AppHealthContribution {
    type Error = AppContractError;
    fn try_from(value: wire::AppHealthContribution) -> Result<Self, Self::Error> {
        Ok(Self::new(
            value
                .status
                .as_known()
                .ok_or_else(AppContractError::invalid_enum)?
                .try_into()?,
        ))
    }
}

impl From<AppRegistration> for wire::AppRegistration {
    fn from(value: AppRegistration) -> Self {
        Self {
            metadata: wire::AppMetadata::from(value.metadata().clone()).into(),
            dependencies: value
                .dependencies()
                .iter()
                .cloned()
                .map(Into::into)
                .collect(),
            ..Default::default()
        }
    }
}
impl TryFrom<wire::AppRegistration> for AppRegistration {
    type Error = AppContractError;
    fn try_from(value: wire::AppRegistration) -> Result<Self, Self::Error> {
        let mut result = Self::new(
            value
                .metadata
                .into_option()
                .ok_or_else(AppContractError::missing)?
                .try_into()?,
        );
        for dependency in value.dependencies {
            result = result.with_dependency(dependency.try_into()?);
        }
        Ok(result)
    }
}
