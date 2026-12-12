// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use axum::body::Body;
use bytes::Bytes;
use http_body_util::BodyExt;
use zeroize::Zeroizing;

use crate::error::RequestError;

use crate::limits::McpRequestLimit;

pub(crate) async fn collect(
    mut body: Body,
    limit: McpRequestLimit,
) -> Result<Zeroizing<Vec<u8>>, RequestError> {
    let maximum = usize::try_from(limit.bytes()).map_err(|_| RequestError::BodyLimit)?;
    // A fixed capacity avoids reallocating a partially filled sensitive buffer.
    let mut bytes = Zeroizing::new(Vec::with_capacity(maximum));
    while let Some(frame) = body.frame().await {
        let frame = frame.map_err(|_| RequestError::InvalidJson)?;
        if let Ok(data) = frame.into_data() {
            let length = bytes
                .len()
                .checked_add(data.len())
                .ok_or(RequestError::BodyLimit)?;
            if length > maximum {
                return Err(RequestError::BodyLimit);
            }
            bytes.extend_from_slice(&data);
        }
    }
    Ok(bytes)
}

pub(crate) fn replay(bytes: Zeroizing<Vec<u8>>) -> Body {
    // RMCP gets the exact octets that passed preflight. The allocation is
    // cleared when the last transport reference to it is dropped.
    Body::from(Bytes::from_owner(ReplayedBody(bytes)))
}

struct ReplayedBody(Zeroizing<Vec<u8>>);

impl AsRef<[u8]> for ReplayedBody {
    fn as_ref(&self) -> &[u8] {
        self.0.as_slice()
    }
}
