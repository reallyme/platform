// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/app_sdk_contract_binding.proto. Do not edit.

/// Validated host-level app dependency binding.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppDependencyBinding {
    key: AppDependencyBindingKey,
    target: AppDependencyBindingTarget,
}

/// Validated target for a dependency binding.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AppDependencyBindingTarget {
    /// In-process target app.
    InProcess {
        /// Enabled app that implements the downstream port in the same process.
        target_app: AppName,
    },
    /// Remote Connect endpoint.
    RemoteConnect {
        /// Base URL for the remote Connect endpoint.
        base_url: AppDownstreamBaseUrl,
    },
}

const _: fn(AppName, AppPortName) -> AppDependencyBindingKey = AppDependencyBindingKey::new;

const _: fn(&str) -> Result<AppDependencyBindingKey, AppKitError> = AppDependencyBindingKey::parse;

const _: fn(&AppDependencyBindingKey) -> &AppName = AppDependencyBindingKey::source_app;

const _: fn(&AppDependencyBindingKey) -> &AppPortName = AppDependencyBindingKey::port_name;

const _: fn(AppDependencyBindingKey, AppName) -> AppDependencyBinding =
    AppDependencyBinding::in_process;

const _: fn(AppDependencyBindingKey, AppDownstreamBaseUrl) -> AppDependencyBinding =
    AppDependencyBinding::remote_connect;

const _: fn(&AppDependencyBinding) -> &AppDependencyBindingKey = AppDependencyBinding::key;

const _: fn(&AppDependencyBinding) -> &AppDependencyBindingTarget = AppDependencyBinding::target;

const _: fn(&AppDependencyBinding) -> AppDependencyBindingMode = AppDependencyBinding::mode;
