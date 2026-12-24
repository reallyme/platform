// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_http_websocket_connection.proto. Do not edit.

const _: fn(&WebSocketConnectionRuntime) -> WebSocketLimits = WebSocketConnectionRuntime::limits;

const _: fn(&WebSocketConnectionRuntime) -> WebSocketHeartbeatConfig =
    WebSocketConnectionRuntime::heartbeat;

const _: fn(&WebSocketConnectionRuntime) -> WebSocketShutdownConfig =
    WebSocketConnectionRuntime::shutdown_config;

const _: fn(&WebSocketConnectionRuntime) -> ShutdownToken =
    WebSocketConnectionRuntime::shutdown_token;

const _: fn(&WebSocketConnectionHandle) -> ConnectionId = WebSocketConnectionHandle::connection_id;

type WebSocketConnectionHandleTrySendMessageSignature =
    fn(&WebSocketConnectionHandle, WebSocketMessage) -> Result<(), WebSocketSendError>;
const _: WebSocketConnectionHandleTrySendMessageSignature =
    WebSocketConnectionHandle::try_send_message;

const _: fn(WebSocketUpgrade, WebSocketLimits) -> WebSocketUpgrade =
    self::configure_websocket_upgrade;
