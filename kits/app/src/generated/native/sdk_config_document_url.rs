// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/app_sdk_config_document_url.proto. Do not edit.

/// Validated app base URL or origin.
#[derive(Clone, PartialEq, Eq)]
pub struct AppBaseUrl(String);

/// Validated downstream base URL.
#[derive(Clone, PartialEq, Eq)]
pub struct AppDownstreamBaseUrl(String);

const _: fn(&AppBaseUrl) -> &str = AppBaseUrl::as_str;

const _: fn(&AppDownstreamBaseUrl) -> &str = AppDownstreamBaseUrl::as_str;
