// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: Apache-2.0

use super::WireSink;
use crate::{ConnectError, ErrorCode};
use buffa::EncodeSink;

#[test]
fn bounded_wire_sink_rejects_overrun_and_stays_failed() -> Result<(), ConnectError> {
    let mut sink = WireSink::reserve(2)?;
    sink.put_u8(1);
    sink.put_slice(&[2, 3]);
    sink.put_u8(4);
    assert_eq!(sink.bytes.as_slice(), [1]);
    assert!(matches!(sink.finish(), Err(error) if error.code == ErrorCode::Internal));
    Ok(())
}

#[test]
fn wire_sink_rejects_underrun_without_exporting_storage() -> Result<(), ConnectError> {
    let mut sink = WireSink::reserve(2)?;
    sink.put_u8(1);
    assert!(matches!(sink.finish(), Err(error) if error.code == ErrorCode::Internal));
    Ok(())
}

#[test]
fn wire_sink_preserves_exact_little_endian_encoding() -> Result<(), ConnectError> {
    let mut sink = WireSink::reserve(12)?;
    sink.put_u32_le(0x0403_0201);
    sink.put_u64_le(0x0c0b_0a09_0807_0605);
    assert_eq!(
        sink.finish()?.as_ref(),
        [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12]
    );
    Ok(())
}

#[test]
fn empty_wire_sink_has_a_valid_empty_owner() -> Result<(), ConnectError> {
    assert!(WireSink::reserve(0)?.finish()?.is_empty());
    Ok(())
}
