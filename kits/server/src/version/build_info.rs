// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use super::VersionResponse;
use crate::startup::ServerName;

const UNKNOWN_BUILD_VALUE: &str = "unknown";

include!("../generated/native/sdk_version_build_info.rs");

impl BuildInfo {
    /// Constructs build metadata from the host crate's semantic version.
    ///
    /// The server kit is compiled as a dependency, so reading its own Cargo
    /// environment here would advertise the kit's version as the service's.
    pub fn new(server_name: ServerName, service_version: &'static str) -> Self {
        Self::from_parts(server_name, service_version, None, None, None, None)
    }

    /// Constructs build metadata from explicit compile-time-safe inputs.
    ///
    /// This constructor exists for tests and for build systems that want to
    /// pass validated build identity explicitly rather than relying on the
    /// default compile-time environment variables.
    pub fn from_parts(
        server_name: ServerName,
        service_version: &'static str,
        git_sha: Option<&'static str>,
        build_timestamp: Option<&'static str>,
        build_profile: Option<&'static str>,
        rustc_version: Option<&'static str>,
    ) -> Self {
        Self(VersionResponse {
            server_name: server_name.as_str().to_owned(),
            service_version,
            git_sha,
            build_timestamp,
            build_profile,
            rustc_version,
        })
    }

    /// Returns the validated server name.
    pub fn server_name(&self) -> &str {
        self.0.server_name()
    }

    /// Returns the semantic version of the current crate.
    pub const fn service_version(&self) -> &'static str {
        self.0.service_version()
    }

    /// Returns the source-control revision identifier, if provided.
    pub const fn git_sha(&self) -> Option<&'static str> {
        self.0.git_sha()
    }

    /// Returns the source-control revision identifier or a safe fallback.
    pub const fn git_sha_or_unknown(&self) -> &'static str {
        match self.0.git_sha() {
            Some(value) => value,
            None => UNKNOWN_BUILD_VALUE,
        }
    }

    /// Returns the build timestamp, if provided.
    pub const fn build_timestamp(&self) -> Option<&'static str> {
        self.0.build_timestamp()
    }

    /// Returns the build timestamp or a safe fallback.
    pub const fn build_timestamp_or_unknown(&self) -> &'static str {
        match self.0.build_timestamp() {
            Some(value) => value,
            None => UNKNOWN_BUILD_VALUE,
        }
    }

    /// Returns the build profile, if provided.
    pub const fn build_profile(&self) -> Option<&'static str> {
        self.0.build_profile()
    }

    /// Returns the Rust compiler/toolchain version, if provided.
    pub const fn rustc_version(&self) -> Option<&'static str> {
        self.0.rustc_version()
    }
}

#[cfg(test)]
#[path = "build_info_tests.rs"]
mod tests;
