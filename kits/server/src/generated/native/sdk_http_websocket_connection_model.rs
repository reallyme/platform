// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_http_websocket_connection_model.proto. Do not edit.

/// No-op lifecycle hooks for callers that do not need notifications.
#[derive(Debug, Default, Clone, Copy)]
pub struct NoopWebSocketConnectionHooks;

/// Typed identifier for one accepted WebSocket connection.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ConnectionId(Uuid);

/// Stable connection context attached to one WebSocket session.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct WebSocketConnectionContext {
    connection_id: ConnectionId,
    request_id: Option<RequestId>,
    trace_id: Option<TraceId>,
    source_ip: Option<IpAddr>,
}

/// Application-level inbound WebSocket message delivered to a service handler.
///
/// Ping, pong, and close control frames are handled by the infrastructure
/// runtime and are not surfaced to service handlers.
#[derive(Clone, PartialEq, Eq)]
pub enum WebSocketApplicationMessage {
    /// UTF-8 text payload.
    Text(Utf8Bytes),
    /// Binary payload.
    Binary(Bytes),
}

/// Owned representation for handlers that need concrete, detached payload buffers.
#[derive(Clone, PartialEq, Eq)]
pub enum WebSocketApplicationMessageOwned {
    /// UTF-8 text payload.
    Text(String),
    /// Binary payload.
    Binary(Vec<u8>),
}

/// Handler-directed control flow after processing one inbound message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WebSocketHandlerAction {
    /// Keep the connection open.
    Continue,
    /// Close the connection with the provided close reason.
    Close(WebSocketCloseReason),
}

/// Final low-cardinality outcome of a WebSocket connection runtime.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WebSocketConnectionOutcome {
    /// The peer closed the socket.
    PeerClosed,
    /// The server closed the socket intentionally.
    ServerClosed(WebSocketCloseReason),
    /// The handler failed internally and the socket was closed safely.
    HandlerError,
    /// The transport failed unexpectedly.
    TransportError,
}

const _: fn(RuntimeConcurrencyLimit) -> WebSocketConnectionLimiter =
    WebSocketConnectionLimiter::new;

const _: fn(
    &WebSocketConnectionLimiter,
) -> Result<WebSocketConnectionPermit, WebSocketConnectionLimitError> =
    WebSocketConnectionLimiter::try_acquire;

const _: fn(
    &WebSocketConnectionLimiter,
    Option<IpAddr>,
) -> Result<WebSocketConnectionPermit, WebSocketConnectionLimitError> =
    WebSocketConnectionLimiter::try_acquire_for_source;

const _: fn() -> ConnectionId = ConnectionId::generate;

const _: fn(ConnectionId) -> Uuid = ConnectionId::into_uuid;

const _: fn(Option<RequestId>, Option<TraceId>) -> WebSocketConnectionContext =
    WebSocketConnectionContext::new;

const _: fn(WebSocketConnectionContext, IpAddr) -> WebSocketConnectionContext =
    WebSocketConnectionContext::with_source_ip;

const _: fn(WebSocketConnectionContext) -> Option<IpAddr> = WebSocketConnectionContext::source_ip;

const _: fn(WebSocketConnectionContext) -> ConnectionId = WebSocketConnectionContext::connection_id;

const _: fn(WebSocketConnectionContext) -> Option<RequestId> =
    WebSocketConnectionContext::request_id;

const _: fn(WebSocketConnectionContext) -> Option<TraceId> = WebSocketConnectionContext::trace_id;

const _: fn(WebSocketApplicationMessage) -> WebSocketApplicationMessageOwned =
    WebSocketApplicationMessage::into_owned;

const _: fn(&WebSocketApplicationMessageOwned) -> Option<&str> =
    WebSocketApplicationMessageOwned::text;

const _: fn(&WebSocketApplicationMessageOwned) -> Option<&[u8]> =
    WebSocketApplicationMessageOwned::binary;

const _: fn(WebSocketConnectionOutcome) -> WebSocketConnectionOutcomeLabel =
    WebSocketConnectionOutcome::metric_label;
