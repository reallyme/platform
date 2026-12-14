// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use super::{BodyReadErrorReason, MAX_BODY_FRAMES, read_bounded_body};
use crate::config::{RequestBodyLimitBytes, RequestTimeout};
use axum::body::{Body, Bytes};
use futures_util::stream;
use http_body_util::Limited;
use std::{convert::Infallible, time::Duration};
use tokio::time::Instant;

#[tokio::test(start_paused = true)]
async fn exact_frame_and_byte_budgets_survive_fragmented_growth() {
    let maximum = RequestBodyLimitBytes::new(MAX_BODY_FRAMES).unwrap();
    let timeout = RequestTimeout::new(Duration::from_secs(1)).unwrap();
    let frames =
        stream::iter((0..MAX_BODY_FRAMES).map(|_| Ok::<_, Infallible>(Bytes::from_static(b"x"))));
    let bytes = read_bounded_body(Body::from_stream(frames), maximum, timeout)
        .await
        .unwrap();
    assert_eq!(bytes.len(), MAX_BODY_FRAMES);
    assert!(bytes.iter().all(|&byte| byte == b'x'));
}

#[tokio::test(start_paused = true)]
async fn listener_limits_and_single_read_deadlines_survive_adapter_layers() {
    let maximum = RequestBodyLimitBytes::new(16).unwrap();
    let timeout = RequestTimeout::new(Duration::from_secs(1)).unwrap();
    let body = Body::new(Limited::new(Body::from("large"), 4));
    assert!(matches!(
        read_bounded_body(body, maximum, timeout).await,
        Err(BodyReadErrorReason::ByteLimit)
    ));
    let body = Body::from_stream(stream::pending::<Result<Bytes, Infallible>>());
    let start = Instant::now();
    assert!(matches!(
        read_bounded_body(body, maximum, timeout).await,
        Err(BodyReadErrorReason::Timeout)
    ));
    assert_eq!(start.elapsed(), timeout.as_duration());
}
