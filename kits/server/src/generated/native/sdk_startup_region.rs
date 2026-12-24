// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_startup_region.proto. Do not edit.

/// Validated deployment/region label used in safe startup summaries.
///
/// Region is operational metadata, not a trust signal. It is deliberately
/// bounded and low-cardinality so startup summaries can identify the deployment
/// region without accepting arbitrary metadata.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeploymentRegion(String);

const _: fn(&DeploymentRegion) -> &str = DeploymentRegion::as_str;
