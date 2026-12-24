// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/app_sdk_error_contract.proto. Do not edit.

const _: fn(&AppErrorCode) -> &str = AppErrorCode::as_str;

const _: fn(AppErrorCode, AppErrorCategory, AppErrorRetryDisposition) -> AppErrorContract =
    AppErrorContract::new;

const _: fn(&AppErrorContract) -> &AppErrorCode = AppErrorContract::code;

const _: fn(&AppErrorContract) -> AppErrorCategory = AppErrorContract::category;

const _: fn(&AppErrorContract) -> AppErrorRetryDisposition = AppErrorContract::retry;
