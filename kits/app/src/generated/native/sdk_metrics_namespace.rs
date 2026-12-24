// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/app_sdk_metrics_namespace.proto. Do not edit.

/// Validated app metric namespace.
///
/// The namespace should normally match a bounded app name transformed into
/// metric-token form, for example `reallyme_api`. It must never contain tenant,
/// user, request, or product object identifiers.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct AppMetricNamespace(String);

const _: fn(&AppMetricNamespace) -> &str = AppMetricNamespace::as_str;
