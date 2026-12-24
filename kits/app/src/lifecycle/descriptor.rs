// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use super::AppLifecycleName;

include!("../generated/native/app_startup_check_descriptor.rs");

include!("../generated/native/sdk_lifecycle_descriptor.rs");

impl AppStartupCheckDescriptor {
    /// Constructs a startup check descriptor.
    pub const fn new(name: AppLifecycleName) -> Self {
        Self { name }
    }

    /// Returns the startup check name.
    pub const fn name(&self) -> &AppLifecycleName {
        &self.name
    }
}

include!("../generated/native/app_background_task_descriptor.rs");

impl AppBackgroundTaskDescriptor {
    /// Constructs a background task descriptor.
    pub const fn new(name: AppLifecycleName) -> Self {
        Self { name }
    }

    /// Returns the background task name.
    pub const fn name(&self) -> &AppLifecycleName {
        &self.name
    }
}

include!("../generated/native/app_cleanup_hook_descriptor.rs");

impl AppCleanupHookDescriptor {
    /// Constructs a cleanup hook descriptor.
    pub const fn new(name: AppLifecycleName) -> Self {
        Self { name }
    }

    /// Returns the cleanup hook name.
    pub const fn name(&self) -> &AppLifecycleName {
        &self.name
    }
}
