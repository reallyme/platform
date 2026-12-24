// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_http_websocket_limits.proto. Do not edit.

/// Validated inbound WebSocket message size limit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InboundMessageSizeBytes(usize);

/// Validated inbound WebSocket frame size limit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InboundFrameSizeBytes(usize);

/// Validated bounded outbound queue capacity for a connection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OutboundQueueCapacity(usize);

/// Validated WebSocket connection limits.
///
/// These limits bound inbound message parsing at the upgrade layer and bound
/// the runtime's outbound message queue so connections do not accumulate
/// unbounded transport buffers under backpressure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WebSocketLimits {
    max_message_size: InboundMessageSizeBytes,
    max_frame_size: InboundFrameSizeBytes,
    outbound_queue_capacity: OutboundQueueCapacity,
}

const _: fn(usize) -> Result<InboundMessageSizeBytes, WebSocketConfigError> =
    InboundMessageSizeBytes::new;

const _: fn(InboundMessageSizeBytes) -> usize = InboundMessageSizeBytes::as_usize;

const _: fn(usize) -> Result<InboundFrameSizeBytes, WebSocketConfigError> =
    InboundFrameSizeBytes::new;

const _: fn(InboundFrameSizeBytes) -> usize = InboundFrameSizeBytes::as_usize;

const _: fn(usize) -> Result<OutboundQueueCapacity, WebSocketConfigError> =
    OutboundQueueCapacity::new;

const _: fn(OutboundQueueCapacity) -> usize = OutboundQueueCapacity::as_usize;

const _: fn(
    InboundMessageSizeBytes,
    InboundFrameSizeBytes,
    OutboundQueueCapacity,
) -> Result<WebSocketLimits, WebSocketConfigError> = WebSocketLimits::new;

const _: fn() -> WebSocketLimits = WebSocketLimits::safe_defaults;

const _: fn(WebSocketLimits) -> InboundMessageSizeBytes = WebSocketLimits::max_message_size;

const _: fn(WebSocketLimits) -> InboundFrameSizeBytes = WebSocketLimits::max_frame_size;

const _: fn(WebSocketLimits) -> OutboundQueueCapacity = WebSocketLimits::outbound_queue_capacity;

/// Conservative default maximum inbound message size in bytes.
pub const DEFAULT_INBOUND_MESSAGE_SIZE_BYTES: usize = 65536;

/// Conservative default maximum inbound frame size in bytes.
pub const DEFAULT_INBOUND_FRAME_SIZE_BYTES: usize = 16384;

/// Conservative default bounded outbound queue capacity.
pub const DEFAULT_OUTBOUND_QUEUE_CAPACITY: usize = 32;

/// Platform maximum inbound message size in bytes.
///
/// This hard ceiling prevents a service misconfiguration from allowing a
/// single WebSocket connection to request arbitrarily large message buffers.
pub const MAX_INBOUND_MESSAGE_SIZE_BYTES: usize = 16777216;

/// Platform maximum inbound frame size in bytes.
///
/// Frames are capped separately so fragmented-message handling cannot be
/// configured into unexpectedly large per-frame allocations.
pub const MAX_INBOUND_FRAME_SIZE_BYTES: usize = 4194304;

/// Platform maximum bounded outbound queue capacity per connection.
///
/// Outbound queues are per connection, so even bounded queues need a platform
/// maximum to avoid multiplying excessive memory by connection count.
pub const MAX_OUTBOUND_QUEUE_CAPACITY: usize = 1024;
