// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: Apache-2.0

use http::{HeaderMap, Method, Request, Response, StatusCode, header};

use crate::protocol::RequestProtocol;
use crate::{CodecFormat, ConnectError, Protocol};

/// Validate a guarded route before body collection or codec negotiation.
pub(crate) fn admit_request<B>(
    request: &mut Request<B>,
    protocol: Option<&RequestProtocol>,
) -> Result<(), ConnectError> {
    if request.method() != Method::POST {
        return Err(ConnectError::method_not_allowed(
            "guarded RPC requires POST",
        ));
    }
    if request
        .headers()
        .get_all(header::CONTENT_TYPE)
        .iter()
        .count()
        != 1
        || !protocol.is_some_and(|value| {
            value.protocol == Protocol::Connect && value.codec_format == CodecFormat::Proto
        })
    {
        return Err(
            ConnectError::unimplemented("guarded RPC requires Connect protobuf")
                .with_http_status(StatusCode::UNSUPPORTED_MEDIA_TYPE),
        );
    }
    if !identity_encoding(request.headers()) {
        return Err(ConnectError::unimplemented(
            "guarded RPC requires identity encoding",
        ));
    }
    request.headers_mut().remove(header::ACCEPT_ENCODING);
    request.headers_mut().remove("connect-accept-encoding");
    Ok(())
}

/// Admit the response head before a guarded client polls the response body.
pub(crate) fn admit_response<B>(
    response: &Response<B>,
    streaming: bool,
) -> Result<(), ConnectError> {
    let headers = response.headers();
    if !identity_encoding(headers) {
        return Err(ConnectError::data_loss(
            "guarded response requires identity encoding",
        ));
    }
    // Non-success responses use Connect's standard error envelope. A successful
    // call must explicitly declare the negotiated binary framing.
    if !response.status().is_success() {
        return Ok(());
    }
    let expected = Protocol::Connect.response_content_type(CodecFormat::Proto, streaming);
    let mut content_types = headers.get_all(header::CONTENT_TYPE).iter();
    let valid = content_types
        .next()
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.split(';').next())
        .is_some_and(|value| value.trim().eq_ignore_ascii_case(expected));
    if response.status() != StatusCode::OK || !valid || content_types.next().is_some() {
        return Err(ConnectError::data_loss(
            "guarded response requires Connect protobuf",
        ));
    }
    Ok(())
}

fn identity_encoding(headers: &HeaderMap) -> bool {
    [
        header::CONTENT_ENCODING.as_str(),
        "connect-content-encoding",
    ]
    .iter()
    .all(|name| {
        headers
            .get_all(*name)
            .iter()
            .all(|value| value.as_bytes().eq_ignore_ascii_case(b"identity"))
    })
}

#[cfg(test)]
#[path = "protocol_tests.rs"]
mod tests;
