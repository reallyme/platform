// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use super::error::{WebSocketConfigError, WebSocketLimitField, WebSocketValidationErrorReason};

include!("../../generated/native/sdk_http_websocket_limits.rs");

impl InboundMessageSizeBytes {
    /// Creates a validated inbound message size limit.
    pub fn new(value: usize) -> Result<Self, WebSocketConfigError> {
        if value == 0 {
            return Err(WebSocketConfigError::InvalidLimits {
                field: WebSocketLimitField::MaxMessageSizeBytes,
                reason: WebSocketValidationErrorReason::MustBeGreaterThanZero,
            });
        }

        if value > MAX_INBOUND_MESSAGE_SIZE_BYTES {
            return Err(WebSocketConfigError::InvalidLimits {
                field: WebSocketLimitField::MaxMessageSizeBytes,
                reason: WebSocketValidationErrorReason::MustBeLessThanOrEqualToMaximum,
            });
        }

        Ok(Self(value))
    }

    /// Returns the limit in bytes.
    pub const fn as_usize(self) -> usize {
        self.0
    }

    fn safe_default() -> Self {
        Self(DEFAULT_INBOUND_MESSAGE_SIZE_BYTES)
    }
}

impl InboundFrameSizeBytes {
    /// Creates a validated inbound frame size limit.
    pub fn new(value: usize) -> Result<Self, WebSocketConfigError> {
        if value == 0 {
            return Err(WebSocketConfigError::InvalidLimits {
                field: WebSocketLimitField::MaxFrameSizeBytes,
                reason: WebSocketValidationErrorReason::MustBeGreaterThanZero,
            });
        }

        if value > MAX_INBOUND_FRAME_SIZE_BYTES {
            return Err(WebSocketConfigError::InvalidLimits {
                field: WebSocketLimitField::MaxFrameSizeBytes,
                reason: WebSocketValidationErrorReason::MustBeLessThanOrEqualToMaximum,
            });
        }

        Ok(Self(value))
    }

    /// Returns the limit in bytes.
    pub const fn as_usize(self) -> usize {
        self.0
    }

    fn safe_default() -> Self {
        Self(DEFAULT_INBOUND_FRAME_SIZE_BYTES)
    }
}

impl OutboundQueueCapacity {
    /// Creates a validated outbound queue capacity.
    pub fn new(value: usize) -> Result<Self, WebSocketConfigError> {
        if value == 0 {
            return Err(WebSocketConfigError::InvalidLimits {
                field: WebSocketLimitField::OutboundQueueCapacity,
                reason: WebSocketValidationErrorReason::MustBeGreaterThanZero,
            });
        }

        if value > MAX_OUTBOUND_QUEUE_CAPACITY {
            return Err(WebSocketConfigError::InvalidLimits {
                field: WebSocketLimitField::OutboundQueueCapacity,
                reason: WebSocketValidationErrorReason::MustBeLessThanOrEqualToMaximum,
            });
        }

        Ok(Self(value))
    }

    /// Returns the bounded queue capacity.
    pub const fn as_usize(self) -> usize {
        self.0
    }

    fn safe_default() -> Self {
        Self(DEFAULT_OUTBOUND_QUEUE_CAPACITY)
    }
}

impl WebSocketLimits {
    /// Constructs validated WebSocket limits.
    pub fn new(
        max_message_size: InboundMessageSizeBytes,
        max_frame_size: InboundFrameSizeBytes,
        outbound_queue_capacity: OutboundQueueCapacity,
    ) -> Result<Self, WebSocketConfigError> {
        if max_frame_size.as_usize() > max_message_size.as_usize() {
            return Err(WebSocketConfigError::InvalidLimits {
                field: WebSocketLimitField::MaxFrameSizeBytes,
                reason: WebSocketValidationErrorReason::MaxFrameSizeMustNotExceedMaxMessageSize,
            });
        }

        Ok(Self {
            max_message_size,
            max_frame_size,
            outbound_queue_capacity,
        })
    }

    /// Returns a conservative safe default limit set.
    pub fn safe_defaults() -> Self {
        Self {
            max_message_size: InboundMessageSizeBytes::safe_default(),
            max_frame_size: InboundFrameSizeBytes::safe_default(),
            outbound_queue_capacity: OutboundQueueCapacity::safe_default(),
        }
    }

    /// Returns the maximum inbound message size.
    pub const fn max_message_size(self) -> InboundMessageSizeBytes {
        self.max_message_size
    }

    /// Returns the maximum inbound frame size.
    pub const fn max_frame_size(self) -> InboundFrameSizeBytes {
        self.max_frame_size
    }

    /// Returns the bounded outbound queue capacity.
    pub const fn outbound_queue_capacity(self) -> OutboundQueueCapacity {
        self.outbound_queue_capacity
    }
}

impl Default for WebSocketLimits {
    fn default() -> Self {
        Self::safe_defaults()
    }
}

#[cfg(test)]
#[path = "limits_tests.rs"]
mod tests;
