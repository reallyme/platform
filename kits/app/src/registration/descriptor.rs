// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use super::AppDependency;
use crate::metadata::AppMetadata;

include!("../generated/native/app_registration.rs");

include!("../generated/native/sdk_registration_descriptor.rs");

impl AppRegistration {
    /// Constructs an app registration descriptor without dependencies.
    pub const fn new(metadata: AppMetadata) -> Self {
        Self {
            metadata,
            dependencies: Vec::new(),
        }
    }

    /// Returns app metadata.
    pub const fn metadata(&self) -> &AppMetadata {
        &self.metadata
    }

    /// Adds a required app dependency.
    pub fn with_dependency(mut self, dependency: AppDependency) -> Self {
        self.dependencies.push(dependency);
        self
    }

    /// Returns required app dependencies in declared order.
    pub fn dependencies(&self) -> &[AppDependency] {
        self.dependencies.as_slice()
    }
}
