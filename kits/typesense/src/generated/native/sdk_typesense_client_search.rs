// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/typesense_sdk_typesense_client_search.proto. Do not edit.

impl<'a> SearchRequest<'a> {
    /// Creates a search-as-you-type request.
    #[must_use]
    pub fn search_as_you_type(
        query: &'a SearchQuery,
        query_by: &'a SearchFields,
        page_size: PageSize,
        sort: Option<&'a SortBy>,
        filter: Option<&'a SearchFilter>,
    ) -> Self {
        Self::search_as_you_type_impl(query, query_by, page_size, sort, filter)
    }

    /// Creates a search request using exact query matching.
    #[must_use]
    pub fn search_exact_match(
        query: &'a SearchQuery,
        query_by: &'a SearchFields,
        page_size: PageSize,
        sort: Option<&'a SortBy>,
        filter: Option<&'a SearchFilter>,
    ) -> Self {
        Self::search_exact_match_impl(query, query_by, page_size, sort, filter)
    }

    /// Enables or disables Typesense response cache usage.
    #[must_use]
    pub fn with_cache(mut self, use_cache: bool) -> Self {
        self.use_cache = use_cache;
        self
    }

    /// Sets the requested page.
    #[must_use]
    pub fn with_page(self, page: PageNumber) -> Self {
        self.with_page_impl(page)
    }

    /// Sets cache TTL in seconds.
    #[must_use]
    pub fn with_cache_ttl(self, cache_ttl: u32) -> Self {
        self.with_cache_ttl_impl(cache_ttl)
    }

    /// Enables or disables prefix matching.
    #[must_use]
    pub fn with_prefix(mut self, prefix: bool) -> Self {
        self.prefix = prefix;
        self
    }

    /// Sets per-field query weighting.
    #[must_use]
    pub fn with_query_by_weights(self, query_by_weights: &'a SearchQueryWeights) -> Self {
        self.with_query_by_weights_impl(query_by_weights)
    }

    /// Limits fields returned in the payload.
    ///
    /// Use [Self::with_include_projection] for larger field lists.
    #[must_use]
    pub fn with_include_fields(self, include_fields: &'a SearchFields) -> Self {
        self.with_include_fields_impl(include_fields)
    }

    /// Excludes fields from the payload.
    ///
    /// Use [Self::with_exclude_projection] for larger field lists.
    #[must_use]
    pub fn with_exclude_fields(self, exclude_fields: &'a SearchFields) -> Self {
        self.with_exclude_fields_impl(exclude_fields)
    }

    /// Includes only the document fields named in the [projection](SearchProjectionFields).
    #[must_use]
    pub fn with_include_projection(self, fields: &'a SearchProjectionFields) -> Self {
        self.with_include_projection_impl(fields)
    }

    /// Excludes the document fields named in the [projection](SearchProjectionFields).
    #[must_use]
    pub fn with_exclude_projection(self, fields: &'a SearchProjectionFields) -> Self {
        self.with_exclude_projection_impl(fields)
    }

    /// Explicitly sets highlighted fields.
    #[must_use]
    pub fn with_highlight_fields(self, highlight_fields: &'a SearchFields) -> Self {
        self.with_highlight_fields_impl(highlight_fields)
    }

    /// Sets typos threshold.
    #[must_use]
    pub fn with_num_typos(self, num_typos: u8) -> Self {
        self.with_num_typos_impl(num_typos)
    }

    /// Sets drop-tokens threshold.
    #[must_use]
    pub fn with_drop_tokens_threshold(self, drop_tokens_threshold: f32) -> Self {
        self.with_drop_tokens_threshold_impl(drop_tokens_threshold)
    }
}

impl<'a> MultiSearchRequestItem<'a> {
    /// Creates one merged query.
    #[must_use]
    pub fn new(
        collection: &'a CollectionName,
        q: &'a SearchQuery,
        query_by: &'a SearchFields,
        filter_by: Option<&'a SearchFilter>,
        sort_by: Option<&'a SortBy>,
        page: PageNumber,
        per_page: PageSize,
    ) -> Self {
        Self::new_impl(collection, q, query_by, filter_by, sort_by, page, per_page)
    }

    /// Converts a standard request into a merge-search request item.
    #[must_use]
    pub fn from_request(collection: &'a CollectionName, request: &'a SearchRequest<'a>) -> Self {
        Self::from_request_impl(collection, request)
    }
}

impl<'a> MultiSearchRequest<'a> {
    /// Maximum number of searches in a single request.
    pub const MAX_SEARCHES: usize = 16;

    /// Creates a multi-search payload.
    pub fn new(searches: Vec<MultiSearchRequestItem<'a>>) -> TypesenseResult<Self> {
        Self::new_impl(searches)
    }

    /// Returns the list of queries.
    #[must_use]
    pub fn searches(&self) -> &[MultiSearchRequestItem<'a>] {
        &self.searches
    }
}

const _: fn(MultiSearchResponse, usize) -> TypesenseResult<MultiSearchResponse> =
    MultiSearchResponse::validate;
