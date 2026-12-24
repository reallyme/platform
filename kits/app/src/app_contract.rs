// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Generated application contracts; domain conversions validate their invariants.

#[allow(missing_docs)]
#[path = "generated/app/mod.rs"]
mod generated;

pub use crate::wire_contract::error::{AppContractError, AppContractErrorReason};
pub use generated::reallyme::platform::app::v1::{
    AppAdapterKind, AppBackgroundTaskDescriptor, AppCapability, AppCleanupHookDescriptor,
    AppConfigFormat, AppConfigSource, AppDependency, AppDescriptor, AppErrorCategory,
    AppErrorContract, AppErrorRetryDisposition, AppHealthContribution, AppHealthStatus,
    AppMetadata, AppPermission, AppRegistration, AppStartupCheckDescriptor,
};
