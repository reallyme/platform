// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme.platform.native.v1.ConnectProtocolEncoding. Do not edit.

/// Default Connect protocol encoding.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ConnectProtocolEncoding {
    /// Binary protobuf request/response bodies are the default.
    #[default]
    ProtobufBinary,
}
