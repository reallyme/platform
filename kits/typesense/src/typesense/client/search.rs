// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use crate::typesense::error::TypesenseResult;
use crate::typesense::{
    CollectionName, PageNumber, PageSize, SearchFields, SearchFilter, SearchProjectionFields,
    SearchQuery, SearchQueryWeights, SortBy, TypesenseError, TypesenseRequestReason,
};
use std::borrow::Cow;

include!("../../generated/search.rs");

include!("../../generated/native/sdk_typesense_client_search.rs");

impl<'a> SearchRequest<'a> {
    fn search_as_you_type_impl(
        query: &'a SearchQuery,
        query_by: &'a SearchFields,
        page_size: PageSize,
        sort: Option<&'a SortBy>,
        filter: Option<&'a SearchFilter>,
    ) -> Self {
        Self {
            q: query.as_str(),
            query_by: query_by.to_query_by_parameter(),
            filter_by: filter.map(|value| Cow::Borrowed(value.to_filter_by_parameter())),
            sort_by: sort.map(SortBy::to_query_value),
            use_cache: true,
            cache_ttl: None,
            query_by_weights: None,
            prefix: true,
            page: PageNumber::FIRST.get(),
            per_page: page_size.get(),
            include_fields: None,
            exclude_fields: None,
            highlight_fields: None,
            num_typos: None,
            drop_tokens_threshold: None,
        }
    }

    fn search_exact_match_impl(
        query: &'a SearchQuery,
        query_by: &'a SearchFields,
        page_size: PageSize,
        sort: Option<&'a SortBy>,
        filter: Option<&'a SearchFilter>,
    ) -> Self {
        let mut request = Self::search_as_you_type(query, query_by, page_size, sort, filter);
        request.prefix = false;
        request
    }

    fn with_page_impl(mut self, page: PageNumber) -> Self {
        self.page = page.get();
        self
    }

    fn with_cache_ttl_impl(mut self, cache_ttl: u32) -> Self {
        self.cache_ttl = Some(cache_ttl);
        self
    }

    fn with_query_by_weights_impl(mut self, query_by_weights: &'a SearchQueryWeights) -> Self {
        self.query_by_weights = Some(query_by_weights.as_str());
        self
    }

    fn with_include_fields_impl(mut self, include_fields: &'a SearchFields) -> Self {
        self.include_fields = Some(include_fields.to_query_by_parameter());
        self
    }

    fn with_exclude_fields_impl(mut self, exclude_fields: &'a SearchFields) -> Self {
        self.exclude_fields = Some(exclude_fields.to_query_by_parameter());
        self
    }

    fn with_include_projection_impl(mut self, fields: &'a SearchProjectionFields) -> Self {
        self.include_fields = Some(fields.as_str());
        self
    }

    fn with_exclude_projection_impl(mut self, fields: &'a SearchProjectionFields) -> Self {
        self.exclude_fields = Some(fields.as_str());
        self
    }

    fn with_highlight_fields_impl(mut self, highlight_fields: &'a SearchFields) -> Self {
        self.highlight_fields = Some(highlight_fields.to_query_by_parameter());
        self
    }

    fn with_num_typos_impl(mut self, num_typos: u8) -> Self {
        self.num_typos = Some(num_typos);
        self
    }

    fn with_drop_tokens_threshold_impl(mut self, drop_tokens_threshold: f32) -> Self {
        self.drop_tokens_threshold = Some(drop_tokens_threshold);
        self
    }
}

impl<'a> MultiSearchRequestItem<'a> {
    fn new_impl(
        collection: &'a CollectionName,
        q: &'a SearchQuery,
        query_by: &'a SearchFields,
        filter_by: Option<&'a SearchFilter>,
        sort_by: Option<&'a SortBy>,
        page: PageNumber,
        per_page: PageSize,
    ) -> Self {
        Self {
            collection: collection.as_str(),
            q: q.as_str(),
            query_by: query_by.to_query_by_parameter(),
            filter_by: filter_by.map(|value| Cow::Borrowed(value.to_filter_by_parameter())),
            sort_by: sort_by.map(SortBy::to_query_value),
            use_cache: true,
            cache_ttl: None,
            query_by_weights: None,
            prefix: true,
            page: page.get(),
            per_page: per_page.get(),
            include_fields: None,
            exclude_fields: None,
            highlight_fields: None,
            num_typos: None,
            drop_tokens_threshold: None,
        }
    }

    fn from_request_impl(collection: &'a CollectionName, request: &'a SearchRequest<'a>) -> Self {
        Self {
            collection: collection.as_str(),
            q: request.q,
            query_by: request.query_by,
            filter_by: request.filter_by.clone(),
            sort_by: request.sort_by,
            use_cache: request.use_cache,
            cache_ttl: request.cache_ttl,
            query_by_weights: request.query_by_weights,
            prefix: request.prefix,
            page: request.page,
            per_page: request.per_page,
            include_fields: request.include_fields,
            exclude_fields: request.exclude_fields,
            highlight_fields: request.highlight_fields,
            num_typos: request.num_typos,
            drop_tokens_threshold: request.drop_tokens_threshold,
        }
    }
}

impl<'a> MultiSearchRequest<'a> {
    fn new_impl(searches: Vec<MultiSearchRequestItem<'a>>) -> TypesenseResult<Self> {
        if searches.is_empty() {
            return Err(TypesenseError::InvalidRequest {
                reason: TypesenseRequestReason::EmptyMultiSearch,
            });
        }
        if searches.len() > Self::MAX_SEARCHES {
            return Err(TypesenseError::InvalidRequest {
                reason: TypesenseRequestReason::TooManyMultiSearches,
            });
        }
        Ok(Self { searches })
    }
}

impl MultiSearchResponse {
    /// Rejects omitted or failed sub-searches even when the HTTP batch was 200.
    pub fn validate(self, expected_searches: usize) -> TypesenseResult<Self> {
        if self.results.len() != expected_searches {
            return Err(TypesenseError::Transport {
                reason: crate::typesense::TypesenseTransportReason::InvalidResponseBody,
            });
        }
        for search in &self.results {
            if search.error_present {
                return Err(TypesenseError::Transport {
                    reason: crate::typesense::TypesenseTransportReason::InvalidResponseBody,
                });
            }
            if let Some(code) = search.code {
                let status =
                    reqwest::StatusCode::from_u16(code).map_err(|_| TypesenseError::Transport {
                        reason: crate::typesense::TypesenseTransportReason::InvalidResponseBody,
                    })?;
                if !status.is_success() {
                    return Err(crate::typesense::error::map_status(status));
                }
            }
            if search.page == 0 {
                // A successful search result has a one-based page. Empty
                // objects and unclassified error bodies must not become an
                // apparently valid empty search.
                return Err(TypesenseError::Transport {
                    reason: crate::typesense::TypesenseTransportReason::InvalidResponseBody,
                });
            }
        }
        Ok(self)
    }
}

#[cfg(test)]
#[path = "search_tests.rs"]
mod tests;
