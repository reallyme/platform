// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/foundationdb_sdk_keys_codec.proto. Do not edit.

/// Encodes a typed key into FoundationDB tuple bytes.
pub trait KeyEncoder {
    /// Returns the encoded key.
    fn encode_key(&self) -> Bytes;
}
