// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Host-bound JSON POSTs for receivers without an RPC codec.

use axum::http::{Request, StatusCode, Uri};
use bytes::Bytes;
use http_body_util::Full;
use serde::de::IgnoredAny;
use zeroize::Zeroizing;

use super::{MAX_EVENT, WebhookEndpoint, WebhookErrorReason, post_body, read_ack};

const MAX_PATH_BYTES: usize = 2048;

include!("../generated/native/sdk_webhook_json.rs");

/// A fixed JSON webhook route with the same mTLS identity and shared capacity
/// as its provisioned endpoint. The route cannot be changed by an event.
#[derive(Clone)]
pub struct JsonWebhookEndpoint {
    endpoint: WebhookEndpoint,
    path: Uri,
}

impl JsonWebhookEndpoint {
    /// Bind a host-approved origin-relative path with unreserved ASCII segments.
    /// The path is routing metadata and must never contain a bearer secret.
    ///
    /// # Errors
    /// Rejects absolute URLs, query strings, fragments, escapes, traversal,
    /// ambiguous separators and paths longer than 2,048 bytes.
    pub fn new(endpoint: WebhookEndpoint, path: &str) -> Result<Self, WebhookErrorReason> {
        Ok(Self {
            endpoint,
            path: parse_path(path)?,
        })
    }

    /// POST exactly one serialized JSON document. A completed 2xx response
    /// with at most 4 KiB of uncompressed data is a transport acknowledgement.
    /// For a typed reply use the unary Connect transport instead.
    ///
    /// # Errors
    /// Rejects invalid payloads, overload, failed delivery and invalid responses.
    /// A timeout or transport error does not establish whether the event arrived.
    pub async fn deliver(
        &self,
        payload: Zeroizing<Vec<u8>>,
    ) -> Result<StatusCode, WebhookErrorReason> {
        self.endpoint
            .reserve()?
            .submit(self.request(payload)?, acknowledge)
            .await
    }

    fn request(
        &self,
        payload: Zeroizing<Vec<u8>>,
    ) -> Result<Request<Full<Bytes>>, WebhookErrorReason> {
        if payload.len() > MAX_EVENT
            || std::str::from_utf8(&payload).is_err()
            || serde_json::from_slice::<IgnoredAny>(&payload).is_err()
        {
            return Err(WebhookErrorReason::Request);
        }
        post_body(
            Request::post(self.path.clone()),
            &self.endpoint.authority,
            "application/json",
            payload,
        )
    }
}

fn parse_path(path: &str) -> Result<Uri, WebhookErrorReason> {
    let invalid = WebhookErrorReason::Configuration;
    if path.len() > MAX_PATH_BYTES || !path.starts_with('/') || path.contains("//") {
        return Err(invalid);
    }
    for segment in path.split('/') {
        if matches!(segment, "." | "..")
            || !segment.bytes().all(|byte| {
                byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~')
            })
        {
            return Err(invalid);
        }
    }
    path.parse().map_err(|_| invalid)
}

async fn acknowledge<B: hyper::body::Body<Data = Bytes> + Send + 'static>(
    response: hyper::Response<B>,
) -> Result<StatusCode, WebhookErrorReason>
where
    B::Error: std::error::Error + Send + Sync + 'static,
{
    let status = response.status();
    if !status.is_success() {
        return Err(WebhookErrorReason::Response);
    }
    read_ack(response).await?;
    Ok(status)
}

#[cfg(test)]
#[path = "json_tests.rs"]
mod tests;
