// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: Apache-2.0

use super::WipingBuffer;
use crate::ConnectError;

#[test]
fn keeps_unconsumed_bytes_when_growing_and_discarding_frames() -> Result<(), ConnectError> {
    let mut wire = WipingBuffer::default();
    wire.append(b"first")?;
    wire.append(b"second")?;
    wire.discard_prefix(5)?;
    wire.append(b" third")?;
    assert_eq!(wire.into_bytes(), b"second third"[..]);
    Ok(())
}

#[test]
fn rejects_a_prefix_larger_than_the_buffer() -> Result<(), ConnectError> {
    let mut wire = WipingBuffer::default();
    wire.append(b"wire")?;
    assert!(wire.discard_prefix(5).is_err());
    assert_eq!(wire.into_bytes(), b"wire"[..]);
    Ok(())
}
