// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Optional private dispatch adapter for hosts that separate event workers
//! from outbound TLS credentials. Public subscription management stays in the app.

use std::{sync::Arc, time::Duration};

use axum::{
    extract::Request,
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Response},
    routing::{MethodRouter, post},
};

use super::{MAX_EVENT, WebhookEncoding, WebhookEndpoint, WebhookErrorReason, validate_method};
use crate::{
    http::{
        BodyReadErrorReason, ErrorCode, HttpListenerIdentity, HttpListenerVisibility,
        JsonErrorResponse, PublicHttpError, RequestBodyLimitBytes, RequestTimeout,
        read_bounded_body, request_id_from_extensions,
    },
    runtime::VerifiedClientCertificate,
};

const UPLOAD_TIMEOUT: Duration = Duration::from_secs(10);

/// Nonblocking lookup of a provisioned destination for a verified dispatcher
/// and an application-selected method. Authorize both on every lookup.
/// Return the same Arc while the registration is live. Replacing or removing
/// it stops pending uploads and withholds replies still in flight. A delivery
/// already sent to the receiver cannot be recalled.
pub type WebhookDirectory = Arc<
    dyn Fn(&VerifiedClientCertificate, &'static str) -> Option<Arc<WebhookEndpoint>> + Send + Sync,
>;

/// Build a POST handler for one generated unary callback. Mount this handler
/// only on a private or internal listener with verified client certificates.
/// The outgoing method is fixed by the host and independent of the mount path.
/// The worker must validate the acknowledgement before committing its cursor.
pub fn relay_route(method: &'static str, directory: WebhookDirectory) -> MethodRouter {
    post(move |request: Request| {
        let directory = directory.clone();
        async move {
            let id = request_id_from_extensions(request.extensions());
            let mut response = match dispatch(request, method, directory).await {
                Ok(response) => response,
                Err(reason) => reason.response(id),
            };
            response.headers_mut().insert(
                header::CACHE_CONTROL,
                header::HeaderValue::from_static("no-store"),
            );
            response
        }
    })
}

#[derive(Debug, thiserror::Error)]
enum RelayErrorReason {
    #[error("callback admission failed")]
    Admission(ErrorCode),
    #[error("callback delivery failed")]
    Delivery(WebhookErrorReason),
}

impl RelayErrorReason {
    fn response(self, id: Option<crate::transport::RequestId>) -> Response {
        let code = match self {
            Self::Admission(code) => code,
            Self::Delivery(WebhookErrorReason::Busy) => ErrorCode::TooManyRequests,
            Self::Delivery(_) => ErrorCode::ServiceUnavailable,
        };
        let error = JsonErrorResponse::from_public_error(PublicHttpError::from_code(code))
            .with_optional_request_id(id);
        match self {
            Self::Delivery(WebhookErrorReason::Timeout) => {
                (StatusCode::GATEWAY_TIMEOUT, error).into_response()
            }
            Self::Delivery(WebhookErrorReason::Transport | WebhookErrorReason::Response) => {
                (StatusCode::BAD_GATEWAY, error).into_response()
            }
            _ => error.into_response(),
        }
    }
}

async fn dispatch(
    request: Request,
    method: &'static str,
    directory: WebhookDirectory,
) -> Result<Response, RelayErrorReason> {
    use RelayErrorReason::Admission;
    let (parts, body) = request.into_parts();
    let peer = parts
        .extensions
        .get::<VerifiedClientCertificate>()
        .ok_or(Admission(ErrorCode::Unauthorized))?;
    let visibility = parts
        .extensions
        .get::<HttpListenerIdentity>()
        .map(HttpListenerIdentity::visibility);
    if !matches!(
        visibility,
        Some(HttpListenerVisibility::Private | HttpListenerVisibility::Internal)
    ) {
        return Err(Admission(ErrorCode::Forbidden));
    }
    validate_method(method).map_err(|_| Admission(ErrorCode::InternalServerError))?;
    let endpoint = directory(peer, method).ok_or(Admission(ErrorCode::Forbidden))?;
    if parts.uri.query().is_some() || parts.headers.contains_key(header::ORIGIN) {
        return Err(Admission(ErrorCode::BadRequest));
    }
    let encoding = encoding(&parts.headers).ok_or(Admission(ErrorCode::UnsupportedMediaType))?;
    let limit = RequestBodyLimitBytes::new(MAX_EVENT)
        .map_err(|_| Admission(ErrorCode::InternalServerError))?;
    let timeout = RequestTimeout::new(UPLOAD_TIMEOUT)
        .map_err(|_| Admission(ErrorCode::InternalServerError))?;
    // Admission must cover buffering as well as the outbound attempt.
    let reservation = endpoint.reserve().map_err(RelayErrorReason::Delivery)?;
    let data = read_bounded_body(body, limit, timeout)
        .await
        .map_err(|reason| {
            Admission(match reason {
                BodyReadErrorReason::ByteLimit | BodyReadErrorReason::FrameLimit => {
                    ErrorCode::PayloadTooLarge
                }
                BodyReadErrorReason::Timeout => ErrorCode::RequestTimeout,
                BodyReadErrorReason::Resources => ErrorCode::ServiceUnavailable,
                BodyReadErrorReason::Transport | BodyReadErrorReason::Trailers => {
                    ErrorCode::BadRequest
                }
            })
        })?;
    let authorized =
        || directory(peer, method).is_some_and(|current| Arc::ptr_eq(&current, &endpoint));
    if !authorized() {
        return Err(Admission(ErrorCode::Forbidden));
    }
    let ack = reservation
        .deliver(method, encoding, data)
        .await
        .map_err(RelayErrorReason::Delivery)?;
    if !authorized() {
        return Err(Admission(ErrorCode::Forbidden));
    }
    Ok(([(header::CONTENT_TYPE, encoding.content_type())], ack).into_response())
}

fn encoding(headers: &HeaderMap) -> Option<WebhookEncoding> {
    for (name, expected) in [
        ("content-encoding", "identity"),
        ("connect-content-encoding", "identity"),
        ("grpc-encoding", "identity"),
        ("connect-protocol-version", "1"),
    ] {
        let mut values = headers.get_all(name).iter();
        if values.next().is_some_and(|value| value != expected) || values.next().is_some() {
            return None;
        }
    }
    let mut values = headers.get_all(header::CONTENT_TYPE).iter();
    let media = values.next()?;
    if values.next().is_some() {
        return None;
    }
    [WebhookEncoding::Json, WebhookEncoding::Protobuf]
        .into_iter()
        .find(|encoding| media == encoding.content_type())
}
