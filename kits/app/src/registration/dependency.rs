// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use crate::metadata::AppName;

include!("../generated/native/app_dependency.rs");

include!("../generated/native/sdk_registration_dependency.rs");

impl AppDependency {
    /// Constructs an app dependency.
    pub const fn new(app_name: AppName) -> Self {
        Self { app_name }
    }

    /// Returns the dependency app name.
    pub const fn app_name(&self) -> &AppName {
        &self.app_name
    }
}
