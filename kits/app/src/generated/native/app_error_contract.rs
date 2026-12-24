// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme.platform.app.v1.AppErrorContract. Do not edit.

/// App-owned protobuf reason catalogs supply code; this envelope carries safe classification.
/// Host-neutral app error contract descriptor.
///
/// This descriptor intentionally contains no free-form messages or dynamic
/// context. Transport adapters map it to HTTP, gRPC, Connect RPC, or Worker
/// error responses without leaking internals.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(
    into = "crate::app_contract::AppErrorContract",
    try_from = "crate::app_contract::AppErrorContract"
)]
pub struct AppErrorContract {
    code: AppErrorCode,
    category: AppErrorCategory,
    retry: AppErrorRetryDisposition,
}
