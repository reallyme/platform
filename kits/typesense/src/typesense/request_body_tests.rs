// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use super::{DocumentBuffer, MAX_REQUEST_BYTES, encode};
use std::io::Write;

#[test]
fn line_boundaries_and_escaped_newlines_are_distinct() {
    let mut body = DocumentBuffer::default();
    for text in ["one\ntwo", "three"] {
        body.append(text).expect("document");
        body.finish_line().expect("separator");
    }
    let bytes = body.finish();
    assert_eq!(bytes.as_ref(), b"\"one\\ntwo\"\n\"three\"\n");
    let retained = bytes.clone();
    drop(bytes);
    assert_eq!(retained.as_ref(), b"\"one\\ntwo\"\n\"three\"\n");
    assert_eq!(
        encode(&["value"]).expect("document").as_ref(),
        br#"["value"]"#
    );
}

#[test]
fn exceeding_the_budget_does_not_partially_append() {
    let mut body = DocumentBuffer::default();
    body.write_all(b"before").expect("prefix");
    let oversized = vec![0; MAX_REQUEST_BYTES];
    assert!(body.write_all(&oversized).is_err());
    assert_eq!(body.finish().as_ref(), b"before");
}
