// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

//! HTTP client wrapper for Typesense operations.
//!
//! `TypesenseClient` is cheap to clone because it wraps a shared
//! `reqwest::Client` with connection pooling. Keep this handle in an `Arc`
//! only when shared mutable state is needed; clones are the intended sharing
//! pattern for normal request fan-out.

mod entropy;
mod request_kind;
mod retry;
mod search;
mod urls;
use super::response_body::{decode_json, read_body};
use reqwest::{Client, StatusCode};
pub use search::{
    MultiSearchHit, MultiSearchRequest, MultiSearchRequestItem, MultiSearchResponse,
    MultiSearchResult, SearchRequest, SearchResultHit, SearchResults,
};
use serde::de::DeserializeOwned;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::time::Duration;

use entropy::{advance_retry_entropy, initial_retry_entropy_seed};
use request_kind::RequestKind;

use crate::typesense::{
    CollectionName, DocumentId, ImportAction, ImportBatch, ImportResult, SearchDocument, SortField,
    TypesenseConfig, TypesenseEndpoint, TypesenseEndpointSelection, TypesenseError,
    TypesenseTransportReason, TypesenseUpstreamReason, error::TypesenseResult,
    parse_import_response_jsonl,
};

const METRIC_REQUESTS_TOTAL: &str = "reallyme_typesense_kit_requests_total";
const METRIC_REQUEST_DURATION_SECONDS: &str = "reallyme_typesense_kit_request_duration_seconds";
const METRIC_REQUEST_ERRORS_TOTAL: &str = "reallyme_typesense_kit_request_errors_total";
const METRIC_REQUEST_RETRIES_TOTAL: &str = "reallyme_typesense_kit_request_retries_total";
const METRIC_REQUESTS_IN_FLIGHT: &str = "reallyme_typesense_kit_requests_in_flight";
const LABEL_OPERATION: &str = "operation";
const LABEL_OUTCOME: &str = "outcome";
const DEFAULT_RETRY_ENTROPY_SEED: u64 = 0x9E37_79B9_7F4A_7C15;
static NEXT_RETRY_ENTROPY_SEED: AtomicU64 = AtomicU64::new(DEFAULT_RETRY_ENTROPY_SEED);

include!("../generated/client.rs");

impl<'a> From<&'a crate::typesense::CollectionSchema> for CollectionSchemaRequest<'a> {
    fn from(schema: &'a crate::typesense::CollectionSchema) -> Self {
        Self {
            name: &schema.name,
            fields: &schema.fields,
            default_sorting_field: schema.default_sorting_field.as_ref(),
        }
    }
}

include!("../generated/native/sdk_typesense_client.rs");

impl Clone for TypesenseClient {
    fn clone(&self) -> Self {
        Self {
            http_client: self.http_client.clone(),
            endpoints: self.endpoints.clone(),
            endpoint_selection: self.endpoint_selection,
            endpoint_cursor: AtomicUsize::new(self.endpoint_cursor.load(Ordering::Relaxed)),
            search_request_timeout: self.search_request_timeout,
            import_request_timeout: self.import_request_timeout,
            max_retries: self.max_retries,
            retry_initial_delay: self.retry_initial_delay,
            retry_max_delay: self.retry_max_delay,
            retry_jitter_percent: self.retry_jitter_percent,
            retry_entropy: AtomicU64::new(self.retry_entropy.load(Ordering::Relaxed)),
        }
    }
}

impl TypesenseClient {
    /// Creates a client from a configured HTTP client and endpoint configuration.
    #[must_use]
    pub(crate) fn new(http_client: Client, config: TypesenseConfig) -> Self {
        let request_timeout = config.request_timeout();
        let import_request_timeout = config
            .import_request_timeout()
            .unwrap_or_else(|| request_timeout.checked_mul(3).unwrap_or(request_timeout));

        Self {
            http_client,
            endpoints: config.endpoints().to_vec(),
            endpoint_selection: config.endpoint_selection(),
            endpoint_cursor: AtomicUsize::new(0),
            search_request_timeout: request_timeout,
            import_request_timeout,
            max_retries: config.max_retries(),
            retry_initial_delay: config.retry_initial_delay(),
            retry_max_delay: config.retry_max_delay(),
            retry_jitter_percent: config.retry_jitter_percent(),
            retry_entropy: AtomicU64::new(initial_retry_entropy_seed()),
        }
    }

    async fn health_report_impl(&self) -> TypesenseResult<TypesenseHealthReport> {
        let response = self
            .execute_with_retries(
                self.search_request_timeout,
                |endpoint| self.http_client.get(self.health_url(endpoint)),
                RequestKind::Health,
            )
            .await?;
        let health = decode_json::<HealthResponse>(response).await?;
        if !health.ok {
            return Err(TypesenseError::Upstream {
                reason: TypesenseUpstreamReason::ServiceUnavailable,
                status: StatusCode::SERVICE_UNAVAILABLE,
            });
        }

        Ok(TypesenseHealthReport { ready: true })
    }

    async fn health_check_impl(&self) -> TypesenseResult<()> {
        self.health_report().await.map(|_report| ())
    }

    async fn search_impl<T>(
        &self,
        collection: &CollectionName,
        request: &SearchRequest<'_>,
    ) -> TypesenseResult<SearchResults<T>>
    where
        T: DeserializeOwned,
    {
        let response = self
            .execute_with_retries(
                self.search_request_timeout,
                |endpoint| {
                    self.http_client
                        .get(self.collection_documents_search_url(endpoint, collection))
                        .query(request)
                },
                RequestKind::Search,
            )
            .await?;

        decode_json::<SearchResults<T>>(response).await
    }

    async fn import_documents_impl<T>(
        &self,
        collection: &CollectionName,
        action: ImportAction,
        batch: &ImportBatch<T>,
    ) -> TypesenseResult<ImportResult>
    where
        T: SearchDocument,
    {
        let payload = batch.encode_lines()?;

        let response = self
            .execute_with_retries(
                self.import_request_timeout,
                |endpoint| {
                    self.http_client
                        .post(self.collection_documents_import_url(endpoint, collection))
                        .query(&[("action", action.as_str())])
                        .header("Content-Type", "application/x-ndjson")
                        .body(payload.clone())
                },
                RequestKind::Collection,
            )
            .await?;

        let body = read_body(response).await?;
        let text = std::str::from_utf8(&body).map_err(|_| TypesenseError::Transport {
            reason: TypesenseTransportReason::InvalidResponseBody,
        })?;
        parse_import_response_jsonl(text)?.validate_expected_count(batch.documents().len())
    }

    async fn multi_search_impl(
        &self,
        request: &MultiSearchRequest<'_>,
    ) -> TypesenseResult<MultiSearchResponse> {
        let payload = super::request_body::encode(request)?;
        let response = self
            .execute_with_retries(
                self.search_request_timeout,
                |endpoint| {
                    self.http_client
                        .post(self.multi_search_url(endpoint))
                        .header("Content-Type", "application/json")
                        .body(payload.clone())
                },
                RequestKind::Search,
            )
            .await?;

        decode_json::<MultiSearchResponse>(response)
            .await?
            .validate(request.searches().len())
    }

    async fn create_collection_impl(
        &self,
        schema: &crate::typesense::CollectionSchema,
    ) -> TypesenseResult<crate::typesense::CollectionSchema> {
        let request = CollectionSchemaRequest::from(schema);
        let payload = super::request_body::encode(&request)?;
        let response = self
            .execute_with_retries(
                self.search_request_timeout,
                |endpoint| {
                    self.http_client
                        .post(self.collections_url(endpoint))
                        .header("Content-Type", "application/json")
                        .body(payload.clone())
                },
                RequestKind::CreateCollection,
            )
            .await?;

        let created = decode_json::<crate::typesense::CollectionSchema>(response).await?;

        if let Some(alias) = schema.alias.as_ref() {
            self.upsert_collection_alias(alias, &created.name).await?;
        }

        Ok(created)
    }

    async fn get_collection_impl(
        &self,
        collection: &CollectionName,
    ) -> TypesenseResult<crate::typesense::CollectionSchema> {
        let response = self
            .execute_with_retries(
                self.search_request_timeout,
                |endpoint| {
                    self.http_client
                        .get(self.collection_url(endpoint, collection))
                },
                RequestKind::GetCollection,
            )
            .await?;

        decode_json::<crate::typesense::CollectionSchema>(response).await
    }

    async fn update_collection_impl(
        &self,
        collection: &CollectionName,
        schema: &crate::typesense::CollectionSchema,
    ) -> TypesenseResult<crate::typesense::CollectionSchema> {
        let request = CollectionSchemaUpdateRequest {
            fields: &schema.fields,
        };
        let payload = super::request_body::encode(&request)?;
        self.execute_with_retries(
            self.search_request_timeout,
            |endpoint| {
                self.http_client
                    .patch(self.collection_url(endpoint, collection))
                    .header("Content-Type", "application/json")
                    .body(payload.clone())
            },
            RequestKind::UpdateCollection,
        )
        .await?;

        if let Some(alias) = schema.alias.as_ref() {
            self.upsert_collection_alias(alias, collection).await?;
        }

        // Typesense returns only the changed field list for schema patches,
        // unlike collection creation. Fetching the complete schema keeps this
        // method's return contract stable and verifies the mutation.
        self.get_collection(collection).await
    }

    async fn delete_collection_impl(&self, collection: &CollectionName) -> TypesenseResult<()> {
        self.execute_with_retries(
            self.search_request_timeout,
            |endpoint| {
                self.http_client
                    .delete(self.collection_url(endpoint, collection))
            },
            RequestKind::DeleteCollection,
        )
        .await?;

        Ok(())
    }

    async fn upsert_collection_alias_impl(
        &self,
        alias: &CollectionName,
        collection: &CollectionName,
    ) -> TypesenseResult<()> {
        let payload = super::request_body::encode(&AliasRequest {
            collection_name: collection.as_str(),
        })?;
        self.execute_with_retries(
            self.search_request_timeout,
            |endpoint| {
                self.http_client
                    .put(self.collection_alias_url(endpoint, alias))
                    .header("Content-Type", "application/json")
                    .body(payload.clone())
            },
            RequestKind::UpsertAlias,
        )
        .await?;

        Ok(())
    }

    async fn delete_collection_alias_impl(&self, alias: &CollectionName) -> TypesenseResult<()> {
        self.execute_with_retries(
            self.search_request_timeout,
            |endpoint| {
                self.http_client
                    .delete(self.collection_alias_url(endpoint, alias))
            },
            RequestKind::DeleteAlias,
        )
        .await?;

        Ok(())
    }

    async fn upsert_document_impl(
        &self,
        collection: &CollectionName,
        payload: bytes::Bytes,
    ) -> TypesenseResult<()> {
        self.execute_with_retries(
            self.search_request_timeout,
            |endpoint| {
                self.http_client
                    .post(self.collection_documents_url(endpoint, collection))
                    .query(&[("action", "upsert")])
                    .header("Content-Type", "application/json")
                    .body(payload.clone())
            },
            RequestKind::UpsertDocument,
        )
        .await?;

        Ok(())
    }

    async fn get_document_impl<T>(
        &self,
        collection: &CollectionName,
        document_id: &DocumentId,
    ) -> TypesenseResult<T>
    where
        T: DeserializeOwned,
    {
        let response = self
            .execute_with_retries(
                self.search_request_timeout,
                |endpoint| {
                    self.http_client.get(self.collection_document_url(
                        endpoint,
                        collection,
                        document_id,
                    ))
                },
                RequestKind::GetDocument,
            )
            .await?;

        decode_json::<T>(response).await
    }

    async fn delete_document_impl(
        &self,
        collection: &CollectionName,
        document_id: &DocumentId,
    ) -> TypesenseResult<()> {
        self.execute_with_retries(
            self.search_request_timeout,
            |endpoint| {
                self.http_client.delete(self.collection_document_url(
                    endpoint,
                    collection,
                    document_id,
                ))
            },
            RequestKind::DeleteDocument,
        )
        .await?;

        Ok(())
    }
}

#[cfg(test)]
mod tests;
