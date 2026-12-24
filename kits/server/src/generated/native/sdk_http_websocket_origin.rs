// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_http_websocket_origin.proto. Do not edit.

const _: fn(&HeaderMap, Option<&ExternalRequestOrigin>) -> bool = self::websocket_same_origin;

const _: fn(&HeaderMap, &Uri, Option<&ExternalRequestOrigin>) -> bool =
    self::websocket_same_origin_with_external_origin;
