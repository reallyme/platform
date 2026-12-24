// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme.platform.http.v1.VersionResponse. Do not edit.

/// Validated native view of `VersionResponse`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VersionResponse {
    /// Server name.
    pub(super) server_name: String,
    /// Service version.
    pub(super) service_version: &'static str,
    /// Git sha.
    pub(super) git_sha: Option<&'static str>,
    /// Build timestamp.
    pub(super) build_timestamp: Option<&'static str>,
    /// Build profile.
    pub(super) build_profile: Option<&'static str>,
    /// Rustc version.
    pub(super) rustc_version: Option<&'static str>,
}

impl VersionResponse {
    fn wire_message(&self) -> wire::VersionResponse {
        wire::VersionResponse {
            server_name: Some(self.server_name.to_owned()),
            service_version: Some(self.service_version.to_owned()),
            git_sha: self.git_sha.map_or_else(Value::null, Value::from).into(),
            build_timestamp: self
                .build_timestamp
                .map_or_else(Value::null, Value::from)
                .into(),
            build_profile: self
                .build_profile
                .map_or_else(Value::null, Value::from)
                .into(),
            rustc_version: self
                .rustc_version
                .map_or_else(Value::null, Value::from)
                .into(),
            ..Default::default()
        }
    }
}

impl serde::Serialize for VersionResponse {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serde::Serialize::serialize(&self.wire_message(), serializer)
    }
}
