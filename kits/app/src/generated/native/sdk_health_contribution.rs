// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/app_sdk_health_contribution.proto. Do not edit.

const _: fn(AppHealthStatus) -> AppHealthContribution = AppHealthContribution::new;

const _: fn() -> AppHealthContribution = AppHealthContribution::ready;

const _: fn() -> AppHealthContribution = AppHealthContribution::not_ready;

const _: fn(AppHealthContribution) -> AppHealthStatus = AppHealthContribution::status;

const _: fn() -> AppHealthContribution = self::ready_app_health_contribution;
