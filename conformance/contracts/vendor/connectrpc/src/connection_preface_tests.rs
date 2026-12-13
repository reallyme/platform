// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use super::{HTTP2_PREFACE, read_connection_preface};
use tokio::io::{AsyncReadExt, AsyncWriteExt, duplex};

#[tokio::test(start_paused = true)]
async fn fragmented_preface_is_replayed_before_remaining_stream_bytes() {
    let (mut client, server) = duplex(HTTP2_PREFACE.len() * 2);
    client.write_all(&HTTP2_PREFACE[..8]).await.unwrap();
    let task = tokio::spawn(read_connection_preface(server, None));
    tokio::task::yield_now().await;
    assert!(!task.is_finished());

    client.write_all(&HTTP2_PREFACE[8..]).await.unwrap();
    client.write_all(b"remaining").await.unwrap();
    let mut selected = task.await.unwrap().unwrap();
    let mut prefix = [0; HTTP2_PREFACE.len()];
    for chunk in prefix.chunks_mut(3) {
        selected.read_exact(chunk).await.unwrap();
    }
    assert_eq!(&prefix, HTTP2_PREFACE);

    let mut remaining = [0; 9];
    selected.read_exact(&mut remaining).await.unwrap();
    assert_eq!(&remaining, b"remaining");
}
