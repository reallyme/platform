// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use super::error::AppContractError;
use crate::app_contract as wire;
use crate::{AppDescriptor, AppMetricNamespace};

impl From<AppDescriptor> for wire::AppDescriptor {
    fn from(value: AppDescriptor) -> Self {
        Self {
            metadata: wire::AppMetadata::from(value.metadata().clone()).into(),
            config_source: value
                .config_source()
                .cloned()
                .map(wire::AppConfigSource::from)
                .into(),
            metric_namespace: value.metric_namespace().as_str().to_owned(),
            dependencies: value
                .dependencies()
                .iter()
                .cloned()
                .map(Into::into)
                .collect(),
            permissions: value
                .permissions()
                .iter()
                .cloned()
                .map(Into::into)
                .collect(),
            capabilities: value
                .capabilities()
                .iter()
                .cloned()
                .map(Into::into)
                .collect(),
            startup_checks: value
                .startup_checks()
                .iter()
                .cloned()
                .map(Into::into)
                .collect(),
            background_tasks: value
                .background_tasks()
                .iter()
                .cloned()
                .map(Into::into)
                .collect(),
            cleanup_hooks: value
                .cleanup_hooks()
                .iter()
                .cloned()
                .map(Into::into)
                .collect(),
            adapters: value
                .adapters()
                .iter()
                .copied()
                .map(wire::AppAdapterKind::from)
                .map(Into::into)
                .collect(),
            ..Default::default()
        }
    }
}

impl TryFrom<wire::AppDescriptor> for AppDescriptor {
    type Error = AppContractError;
    fn try_from(value: wire::AppDescriptor) -> Result<Self, Self::Error> {
        let metadata = value
            .metadata
            .into_option()
            .ok_or_else(AppContractError::missing)?
            .try_into()?;
        let mut result = Self::new(metadata, AppMetricNamespace::new(value.metric_namespace)?);
        if let Some(source) = value.config_source.into_option() {
            result = result.with_config_source(source.try_into()?);
        }
        for item in value.dependencies {
            result = result.with_dependency(item.try_into()?);
        }
        for item in value.permissions {
            result = result.with_permission(item.try_into()?);
        }
        for item in value.capabilities {
            result = result.with_capability(item.try_into()?);
        }
        for item in value.startup_checks {
            result = result.with_startup_check(item.try_into()?);
        }
        for item in value.background_tasks {
            result = result.with_background_task(item.try_into()?);
        }
        for item in value.cleanup_hooks {
            result = result.with_cleanup_hook(item.try_into()?);
        }
        for adapter in value.adapters {
            result = result.with_adapter(
                adapter
                    .as_known()
                    .ok_or_else(AppContractError::invalid_enum)?
                    .try_into()?,
            );
        }
        Ok(result)
    }
}
