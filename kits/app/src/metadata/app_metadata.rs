// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use super::{AppName, AppVersion};

include!("../generated/native/app_metadata.rs");

include!("../generated/native/sdk_metadata_app_metadata.rs");

impl AppMetadata {
    /// Constructs app metadata.
    pub const fn new(name: AppName, version: AppVersion) -> Self {
        Self { name, version }
    }

    /// Returns the app name.
    pub const fn name(&self) -> &AppName {
        &self.name
    }

    /// Returns the app version.
    pub const fn version(&self) -> &AppVersion {
        &self.version
    }
}
