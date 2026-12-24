// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_http_layers_route_visibility.proto. Do not edit.

type RouteVisibilityLayerSignature = fn(
    HttpListenerName,
    HttpListenerVisibility,
    Option<HttpRateLimitTierName>,
    Arc<Vec<(HttpRateLimitTierName, HttpRateLimitTierPolicy)>>,
    &HttpRouteVisibilityPolicy,
) -> RouteVisibilityLayer;
const _: RouteVisibilityLayerSignature = self::route_visibility_layer;
