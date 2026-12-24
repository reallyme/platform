// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_version_response.proto. Do not edit.

const _: fn(&BuildInfo) -> VersionResponse = VersionResponse::from_build_info;

const _: fn(&VersionResponse) -> &str = VersionResponse::server_name;

const _: fn(&VersionResponse) -> &'static str = VersionResponse::service_version;

const _: fn(&VersionResponse) -> Option<&'static str> = VersionResponse::git_sha;

const _: fn(&VersionResponse) -> Option<&'static str> = VersionResponse::build_timestamp;

const _: fn(&VersionResponse) -> Option<&'static str> = VersionResponse::build_profile;

const _: fn(&VersionResponse) -> Option<&'static str> = VersionResponse::rustc_version;
