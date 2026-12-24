// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/typesense/v1/typesense.proto. Do not edit.
/// Typesense uses snake_case JSON, numeric 64-bit fields, and collection-specific
/// document types. Generate borrowed query parameters and typed result projections.
/// Search request parameters sent to Typesense.
#[derive(serde::Serialize)]
pub struct SearchRequest<'a> {
    q: &'a str,
    query_by: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    filter_by: Option<Cow<'a, str>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    sort_by: Option<&'a str>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    use_cache: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    cache_ttl: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    query_by_weights: Option<&'a str>,
    prefix: bool,
    page: u32,
    per_page: u8,
    #[serde(skip_serializing_if = "Option::is_none")]
    include_fields: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    exclude_fields: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    highlight_fields: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    num_typos: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    drop_tokens_threshold: Option<f32>,
}

/// One search request item inside a merged multi-search payload.
#[derive(serde::Serialize)]
pub struct MultiSearchRequestItem<'a> {
    collection: &'a str,
    q: &'a str,
    query_by: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    filter_by: Option<Cow<'a, str>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    sort_by: Option<&'a str>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    use_cache: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    cache_ttl: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    query_by_weights: Option<&'a str>,
    prefix: bool,
    page: u32,
    per_page: u8,
    #[serde(skip_serializing_if = "Option::is_none")]
    include_fields: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    exclude_fields: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    highlight_fields: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    num_typos: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    drop_tokens_threshold: Option<f32>,
}

/// Typesense multi-search request payload.
#[derive(serde::Serialize)]
pub struct MultiSearchRequest<'a> {
    searches: Vec<MultiSearchRequestItem<'a>>,
}

/// One multi-search result container.
#[derive(serde::Deserialize)]
pub struct MultiSearchResponse {
    /// Search payloads in request order.
    #[serde(default)]
    pub results: Vec<MultiSearchResult>,
}

/// A request bucket returned from multi-search.
#[derive(serde::Deserialize)]
pub struct MultiSearchResult {
    /// Matched hits for a sub-search request.
    #[serde(default)]
    pub hits: Vec<MultiSearchHit>,
    /// Number of matches found by Typesense before paging.
    #[serde(default)]
    pub found: u64,
    /// Current one-based result page.
    #[serde(default)]
    pub page: u32,
    /// Per-search HTTP-style failure code returned by Typesense.
    #[serde(default)]
    pub code: Option<u16>,
    /// Record presence only, including null. Never retain error details.
    #[serde(
        rename = "error",
        default,
        deserialize_with = "error_field_was_present"
    )]
    error_present: bool,
}

/// A search hit from multi-search.
#[derive(serde::Deserialize)]
pub struct MultiSearchHit {
    /// Raw search document payload.
    pub document: serde_json::Value,
    /// Opaque Typesense text-match score used only for relative ordering.
    #[serde(default)]
    pub text_match: Option<u64>,
}

/// Typesense search response.
#[derive(serde::Deserialize)]
#[serde(bound(deserialize = "T: serde::Deserialize<'de>"))]
pub struct SearchResults<T> {
    /// Matching hits.
    #[serde(default)]
    pub hits: Vec<SearchResultHit<T>>,
    /// Number of matches found by Typesense before paging.
    #[serde(default)]
    pub found: u64,
    /// Number of documents considered by the query engine.
    #[serde(default)]
    pub out_of: u64,
    /// Current page returned by Typesense.
    #[serde(default)]
    pub page: u32,
    /// Search latency in milliseconds as reported by Typesense.
    #[serde(default)]
    pub search_time_ms: u64,
    /// Optional facet counts returned by Typesense.
    #[serde(default)]
    pub facet_counts: Option<Vec<serde_json::Value>>,
}

/// One Typesense search hit.
#[derive(serde::Deserialize)]
#[serde(bound(deserialize = "T: serde::Deserialize<'de>"))]
pub struct SearchResultHit<T> {
    /// Document payload.
    pub document: T,
}
fn error_field_was_present<'de, D>(deserializer: D) -> Result<bool, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let _ = <serde::de::IgnoredAny as serde::Deserialize>::deserialize(deserializer)?;
    Ok(true)
}
