// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_version_build_info.proto. Do not edit.

/// Immutable build metadata exposed by service info endpoints.
///
/// This type is intended to remain safe for public `/version` responses and
/// other operator-facing build identity surfaces. It must never include
/// secrets, credentials, tokens, raw environment values, or other sensitive
/// runtime state.
///
/// Build metadata is sourced strictly from compile-time environment variables
/// or explicit constructor inputs. This type never reads the filesystem and
/// never shells out to Git or other local tooling at runtime.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BuildInfo(pub(super) VersionResponse);

const _: fn(ServerName, &'static str) -> BuildInfo = BuildInfo::new;

type BuildInfoFromPartsSignature = fn(
    ServerName,
    &'static str,
    Option<&'static str>,
    Option<&'static str>,
    Option<&'static str>,
    Option<&'static str>,
) -> BuildInfo;
const _: BuildInfoFromPartsSignature = BuildInfo::from_parts;

const _: fn(&BuildInfo) -> &str = BuildInfo::server_name;

const _: fn(&BuildInfo) -> &'static str = BuildInfo::service_version;

const _: fn(&BuildInfo) -> Option<&'static str> = BuildInfo::git_sha;

const _: fn(&BuildInfo) -> &'static str = BuildInfo::git_sha_or_unknown;

const _: fn(&BuildInfo) -> Option<&'static str> = BuildInfo::build_timestamp;

const _: fn(&BuildInfo) -> &'static str = BuildInfo::build_timestamp_or_unknown;

const _: fn(&BuildInfo) -> Option<&'static str> = BuildInfo::build_profile;

const _: fn(&BuildInfo) -> Option<&'static str> = BuildInfo::rustc_version;
