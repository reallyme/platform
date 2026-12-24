// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/app_sdk_metrics_record.proto. Do not edit.

const _: fn(&AppMetricNamespace, &AppMetricName) = self::record_app_metric_counter;

type RecordAppMetricCounterByNameSignature =
    fn(&'static str, &'static str) -> Result<(), crate::AppKitError>;
const _: RecordAppMetricCounterByNameSignature = self::record_app_metric_counter_by_name;
