// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme.platform.mcp.v1.TokenIntrospectionRequest. Do not edit.

fn introspection_form(request: TokenIntrospectionRequest) -> Result<Zeroizing<String>, Denial> {
    // Reserve the entire form before writing secrets so growth cannot release
    // uncleared credentials. Each source byte expands to at most three bytes.
    let mut size = 0usize;
    for (name, value) in [
        ("token", request.token.as_str()),
        ("token_type_hint", request.token_type_hint.as_str()),
        ("client_id", request.client_id.as_str()),
        ("client_secret", request.client_secret.as_str()),
    ] {
        size = value
            .len()
            .checked_mul(3)
            .and_then(|n| n.checked_add(name.len()))
            .and_then(|n| n.checked_add(2))
            .and_then(|n| n.checked_add(size))
            .filter(|n| *n <= MAXIMUM_FORM_BYTES)
            .ok_or(Denial::Unavailable)?;
    }
    let mut buffer = String::new();
    buffer
        .try_reserve_exact(size)
        .map_err(|_| Denial::Unavailable)?;
    let mut form = url::form_urlencoded::Serializer::new(buffer);
    form.append_pair("token", request.token.as_str());
    form.append_pair("token_type_hint", request.token_type_hint.as_str());
    form.append_pair("client_id", request.client_id.as_str());
    form.append_pair("client_secret", request.client_secret.as_str());
    Ok(Zeroizing::new(form.finish()))
}

fn decode_introspection(body: &[u8]) -> Result<TokenIntrospection, Denial> {
    if body.len() > MAXIMUM_INTROSPECTION_BYTES {
        return Err(Denial::Unavailable);
    }
    serde_json::from_slice(body).map_err(|_| Denial::Unavailable)
}
