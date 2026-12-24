// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use crate::config::AppDownstreamBaseUrl;
use crate::metadata::AppName;
use crate::ports::AppPortName;
use crate::{AppKitError, AppKitErrorReason, AppKitField};

include!("../generated/documents/app_dependency_binding_key.rs");

include!("../generated/native/sdk_contract_binding.rs");

impl AppDependencyBindingKey {
    /// Constructs a binding key from typed app and port names.
    pub const fn new(source_app: AppName, port_name: AppPortName) -> Self {
        Self {
            source_app,
            port_name,
        }
    }

    /// Parses a dotted dependency key, for example `api.handle`.
    pub fn parse(value: &str) -> Result<Self, AppKitError> {
        let Some((source_app, port_name)) = value.split_once('.') else {
            return Err(AppKitError::new(
                AppKitField::DependencyBinding,
                AppKitErrorReason::InvalidCharacter,
            ));
        };

        if port_name.contains('.') {
            return Err(AppKitError::new(
                AppKitField::DependencyBinding,
                AppKitErrorReason::InvalidCharacter,
            ));
        }

        Ok(Self {
            source_app: AppName::new(source_app)?,
            port_name: AppPortName::new(port_name)?,
        })
    }

    /// Returns the app that owns the downstream port.
    pub const fn source_app(&self) -> &AppName {
        &self.source_app
    }

    /// Returns the downstream port name.
    pub const fn port_name(&self) -> &AppPortName {
        &self.port_name
    }
}

include!("../generated/documents/app_dependency_binding_mode.rs");

impl AppDependencyBinding {
    /// Constructs an in-process dependency binding.
    pub const fn in_process(key: AppDependencyBindingKey, target_app: AppName) -> Self {
        Self {
            key,
            target: AppDependencyBindingTarget::InProcess { target_app },
        }
    }

    /// Constructs a remote Connect dependency binding.
    pub const fn remote_connect(
        key: AppDependencyBindingKey,
        base_url: AppDownstreamBaseUrl,
    ) -> Self {
        Self {
            key,
            target: AppDependencyBindingTarget::RemoteConnect { base_url },
        }
    }

    /// Returns the dependency key.
    pub const fn key(&self) -> &AppDependencyBindingKey {
        &self.key
    }

    /// Returns the target binding.
    pub const fn target(&self) -> &AppDependencyBindingTarget {
        &self.target
    }

    /// Returns the host-selected binding mode.
    pub const fn mode(&self) -> AppDependencyBindingMode {
        match self.target {
            AppDependencyBindingTarget::InProcess { .. } => AppDependencyBindingMode::InProcess,
            AppDependencyBindingTarget::RemoteConnect { .. } => {
                AppDependencyBindingMode::RemoteConnect
            }
        }
    }
}

#[cfg(test)]
#[path = "binding_tests.rs"]
mod tests;
