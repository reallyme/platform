// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: Apache-2.0

use http::{Method, Request, StatusCode, header};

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
    if !protocol.is_some_and(|value| {
        value.protocol == Protocol::Connect && value.codec_format == CodecFormat::Proto
    }) {
        return Err(
            ConnectError::unimplemented("guarded RPC requires Connect protobuf")
                .with_http_status(StatusCode::UNSUPPORTED_MEDIA_TYPE),
        );
    }
    for name in [
        header::CONTENT_ENCODING.as_str(),
        "connect-content-encoding",
    ] {
        if request
            .headers()
            .get_all(name)
            .iter()
            .any(|value| !value.as_bytes().eq_ignore_ascii_case(b"identity"))
        {
            return Err(ConnectError::unimplemented(
                "guarded RPC requires identity encoding",
            ));
        }
    }
    request.headers_mut().remove(header::ACCEPT_ENCODING);
    request.headers_mut().remove("connect-accept-encoding");
    Ok(())
}
