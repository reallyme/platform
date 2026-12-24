// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_http_routes.proto. Do not edit.

const _: fn() -> MethodRouter = self::healthz_route;

const _: fn(Readiness) -> MethodRouter = self::readyz_route;

const _: fn(BuildInfo) -> MethodRouter = self::version_route;

const _: fn(MetricsExporter) -> MethodRouter = self::metrics_route;

const _: fn(Readiness, BuildInfo, MetricsExporter) -> Router = self::operational_routes;

/// Canonical liveness path.
pub const HEALTHZ_PATH: &str = "/healthz";

/// Canonical readiness path.
pub const READYZ_PATH: &str = "/readyz";

/// Canonical version path.
pub const VERSION_PATH: &str = "/version";

/// Canonical Prometheus metrics path.
pub const METRICS_PATH: &str = "/metrics";
