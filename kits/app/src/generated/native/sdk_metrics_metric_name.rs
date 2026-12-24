// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/app_sdk_metrics_metric_name.proto. Do not edit.

/// Validated app metric name.
///
/// App metric names are labels under stable app-kit metric instruments rather
/// than dynamically-created metric instruments. This keeps app metrics
/// auditable and avoids accidental metric-name cardinality explosions.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct AppMetricName(String);

const _: fn(&AppMetricName) -> &str = AppMetricName::as_str;
