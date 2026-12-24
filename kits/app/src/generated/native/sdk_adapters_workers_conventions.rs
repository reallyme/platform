// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/app_sdk_adapters_workers_conventions.proto. Do not edit.

/// Host-neutral policy surface for Workers adapters.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WorkersAdapterConventions;

const _: fn(WorkersAdapterConventions) -> bool = WorkersAdapterConventions::forks_product_behavior;

const _: fn(WorkersAdapterConventions) -> bool = WorkersAdapterConventions::reuses_app_core;

const _: fn(WorkersAdapterConventions) -> bool = WorkersAdapterConventions::owns_process_lifecycle;

const _: fn(WorkersAdapterConventions) -> bool =
    WorkersAdapterConventions::requires_wasm32_unknown_unknown;

const _: fn(WorkersAdapterConventions) -> bool = WorkersAdapterConventions::uses_wrangler_dev;

const _: fn(WorkersAdapterConventions) -> bool =
    WorkersAdapterConventions::app_kit_depends_on_workers_rs;

impl WorkersAdapterConventions {
    /// Workers adapters should not fork product behavior.
    pub const FORKS_PRODUCT_BEHAVIOR: bool = false;

    /// Workers adapters should reuse host-neutral app core.
    pub const REUSES_APP_CORE: bool = true;

    /// Workers adapters should not own process lifecycle.
    pub const OWNS_PROCESS_LIFECYCLE: bool = false;

    /// Workers hosts should compile for Wasm.
    pub const REQUIRES_WASM32_UNKNOWN_UNKNOWN: bool = true;

    /// Local development should use Wrangler.
    pub const USES_WRANGLER_DEV: bool = true;

    /// app-kit should not depend directly on workers-rs.
    pub const APP_KIT_DEPENDS_ON_WORKERS_RS: bool = false;
}
