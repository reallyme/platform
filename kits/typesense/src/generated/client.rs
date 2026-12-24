// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/typesense/v1/typesense.proto. Do not edit.
#[derive(serde::Deserialize)]
struct HealthResponse {
    ok: bool,
}

#[derive(serde::Serialize)]
struct AliasRequest<'a> {
    collection_name: &'a str,
}

#[derive(serde::Serialize)]
struct CollectionSchemaRequest<'a> {
    name: &'a CollectionName,
    fields: &'a [crate::typesense::CollectionField],
    #[serde(skip_serializing_if = "Option::is_none")]
    default_sorting_field: Option<&'a SortField>,
}

#[derive(serde::Serialize)]
struct CollectionSchemaUpdateRequest<'a> {
    fields: &'a [crate::typesense::CollectionField],
}
