// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/typesense/v1/typesense.proto. Do not edit.

pub(super) async fn decode_json<T: serde::de::DeserializeOwned>(
    response: Response,
) -> TypesenseResult<T> {
    let body = read_body(response).await?;
    serde_json::from_slice(&body).map_err(|_| invalid_body())
}
