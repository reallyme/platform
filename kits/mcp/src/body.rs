// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::time::Duration;

use axum::body::Body;
use bytes::Bytes;
use reallyme_server_kit::http::{
    BodyReadErrorReason, RequestBodyLimitBytes, RequestTimeout, read_bounded_body,
};
use zeroize::Zeroizing;

use crate::error::RequestError;
use crate::limits::McpRequestLimit;

const MINIMUM_BODY_READ_TIMEOUT: Duration = Duration::from_millis(1);
const DEFAULT_BODY_READ_TIMEOUT: Duration = Duration::from_secs(30);
const MAXIMUM_BODY_READ_TIMEOUT: Duration = Duration::from_secs(60);

#[derive(Clone, Copy)]
pub(crate) struct BodyReadTimeout(Duration);

impl BodyReadTimeout {
    pub(crate) fn new(timeout: Duration) -> Option<Self> {
        (MINIMUM_BODY_READ_TIMEOUT..=MAXIMUM_BODY_READ_TIMEOUT)
            .contains(&timeout)
            .then_some(Self(timeout))
    }
}

impl Default for BodyReadTimeout {
    fn default() -> Self {
        Self(DEFAULT_BODY_READ_TIMEOUT)
    }
}

pub(crate) async fn collect(
    body: Body,
    limit: McpRequestLimit,
    timeout: BodyReadTimeout,
) -> Result<Zeroizing<Vec<u8>>, RequestError> {
    let maximum = usize::try_from(limit.bytes()).map_err(|_| RequestError::BodyLimit)?;
    let limit = RequestBodyLimitBytes::new(maximum).map_err(|_| RequestError::BodyLimit)?;
    let timeout = RequestTimeout::new(timeout.0).map_err(|_| RequestError::Internal)?;
    read_bounded_body(body, limit, timeout)
        .await
        .map_err(|reason| match reason {
            BodyReadErrorReason::ByteLimit => RequestError::BodyLimit,
            BodyReadErrorReason::FrameLimit => RequestError::BodyFrameLimit,
            BodyReadErrorReason::Timeout => RequestError::BodyTimeout,
            BodyReadErrorReason::Resources => RequestError::Internal,
            BodyReadErrorReason::Transport => RequestError::InvalidJson,
            BodyReadErrorReason::Trailers => RequestError::InvalidRequest,
        })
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
