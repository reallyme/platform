// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_observability_metrics_record.proto. Do not edit.

type RecordHttpRequestCompletedSignature =
    fn(HttpMethodLabel, RouteTemplate, HttpStatusClass, Duration);
const _: RecordHttpRequestCompletedSignature = self::record_http_request_completed;

const _: fn(HttpMethodLabel, RouteTemplate, HttpStatusClass) = self::record_http_request_error;

type RecordHttpRequestOutcomeSignature =
    fn(HttpMethodLabel, RouteTemplate, HttpStatusClass, Duration);
const _: RecordHttpRequestOutcomeSignature = self::record_http_request_outcome;

const _: fn(RuntimeQueueLabel) = self::record_runtime_queue_saturation;

const _: fn(RuntimeAppFailureOutcome) = self::record_runtime_app_startup_failure;

const _: fn(RuntimeAppFailureOutcome) = self::record_runtime_app_cleanup_failure;

const _: fn(Arc<str>, usize) = self::record_rate_limit_buckets_live;

const _: fn() = self::record_rate_limit_mutex_poisoned;

const _: fn(&ServerName, &BuildInfo) = self::record_startup_info;

const _: fn(ReadinessState) = self::record_readiness_state;

#[cfg(feature = "http")]
const _: fn(ServerRuntimePhase) = self::record_runtime_phase;
