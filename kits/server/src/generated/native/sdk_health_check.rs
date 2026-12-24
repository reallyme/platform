// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_health_check.proto. Do not edit.

const _: fn() -> HealthResponse = self::liveness_check;

const _: fn(&Readiness) -> HealthResponse = self::readiness_check;
