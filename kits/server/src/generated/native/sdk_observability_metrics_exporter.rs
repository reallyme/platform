// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_observability_metrics_exporter.proto. Do not edit.

/// Prometheus exposure model used by server-kit.
///
/// The runtime intentionally exposes metrics by rendering a handle from the
/// standard `/metrics` operational route. It does not run a separate embedded
/// Prometheus HTTP server, which keeps listener ownership and access policy in
/// one audited server-runtime path.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrometheusExposureModel {
    /// Metrics are rendered through the runtime-owned operational route.
    RenderHandleOperationalRoute,
}

const _: fn(&MetricsExporter) -> String = MetricsExporter::render;

const _: fn(&MetricsExporter) -> PrometheusExposureModel = MetricsExporter::exposure_model;

const _: fn(&ObservabilityConfig) -> Result<MetricsExporter, ObservabilityError> =
    self::install_prometheus_recorder;
