// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/foundationdb_sdk_fdb_config.proto. Do not edit.

/// Validated FoundationDB connector configuration.
///
/// The cluster-file path is deliberately redacted from `Debug` output. Cluster
/// files are not credentials, but their paths commonly disclose deployment
/// topology and should not become routine log metadata.
#[derive(Clone)]
pub struct FdbConfig {
    fdb_cluster_file: Option<String>,
    fdb_api_version: i32,
    health_check_timeout: Duration,
}

const _: fn(FdbConfigInput) -> FdbResult<FdbConfig> = FdbConfig::new;

const _: fn() -> FdbResult<FdbConfig> = FdbConfig::from_env;

const _: fn(&str) -> FdbResult<FdbConfig> = FdbConfig::from_env_prefix;

const _: fn(&FdbConfig) -> Option<&str> = FdbConfig::fdb_cluster_file;

const _: fn(&FdbConfig) -> i32 = FdbConfig::fdb_api_version;

const _: fn(&FdbConfig) -> Duration = FdbConfig::health_check_timeout;
