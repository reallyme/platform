// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/typesense_sdk_typesense_client.proto. Do not edit.

/// Low-cardinality readiness snapshot returned by the Typesense connector.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TypesenseHealthReport {
    /// Whether the selected Typesense node reported itself ready.
    pub ready: bool,
}

/// Reusable Typesense client.
pub struct TypesenseClient {
    http_client: Client,
    endpoints: Vec<TypesenseEndpoint>,
    endpoint_selection: TypesenseEndpointSelection,
    endpoint_cursor: AtomicUsize,
    search_request_timeout: Duration,
    import_request_timeout: Duration,
    max_retries: u8,
    retry_initial_delay: Duration,
    retry_max_delay: Duration,
    retry_jitter_percent: u8,
    retry_entropy: AtomicU64,
}

impl TypesenseClient {
    /// Checks whether a Typesense node is ready to accept requests.
    pub async fn health_report(&self) -> TypesenseResult<TypesenseHealthReport> {
        self.health_report_impl().await
    }

    /// Checks readiness without returning the health snapshot.
    pub async fn health_check(&self) -> TypesenseResult<()> {
        self.health_check_impl().await
    }

    /// Performs a typed search against a collection.
    pub async fn search<T>(
        &self,
        collection: &CollectionName,
        request: &SearchRequest<'_>,
    ) -> TypesenseResult<SearchResults<T>>
    where
        T: DeserializeOwned,
    {
        self.search_impl::<T>(collection, request).await
    }

    /// The encoded batch including line endings must fit in 64 MiB.
    /// Imports one batch of documents using Typesense JSONL bulk import.
    pub async fn import_documents<T>(
        &self,
        collection: &CollectionName,
        action: ImportAction,
        batch: &ImportBatch<T>,
    ) -> TypesenseResult<ImportResult>
    where
        T: serde::Serialize + SearchDocument,
    {
        self.import_documents_impl::<T>(collection, action, batch)
            .await
    }

    /// Executes a multi-search request.
    pub async fn multi_search(
        &self,
        request: &MultiSearchRequest<'_>,
    ) -> TypesenseResult<MultiSearchResponse> {
        self.multi_search_impl(request).await
    }

    /// Creates one collection from a typed schema.
    pub async fn create_collection(
        &self,
        schema: &crate::typesense::CollectionSchema,
    ) -> TypesenseResult<crate::typesense::CollectionSchema> {
        self.create_collection_impl(schema).await
    }

    /// Fetches one collection schema by name.
    pub async fn get_collection(
        &self,
        collection: &CollectionName,
    ) -> TypesenseResult<crate::typesense::CollectionSchema> {
        self.get_collection_impl(collection).await
    }

    /// Updates one existing collection schema.
    pub async fn update_collection(
        &self,
        collection: &CollectionName,
        schema: &crate::typesense::CollectionSchema,
    ) -> TypesenseResult<crate::typesense::CollectionSchema> {
        self.update_collection_impl(collection, schema).await
    }

    /// Deletes one collection.
    pub async fn delete_collection(&self, collection: &CollectionName) -> TypesenseResult<()> {
        self.delete_collection_impl(collection).await
    }

    /// Creates or updates one collection alias to point to a collection.
    pub async fn upsert_collection_alias(
        &self,
        alias: &CollectionName,
        collection: &CollectionName,
    ) -> TypesenseResult<()> {
        self.upsert_collection_alias_impl(alias, collection).await
    }

    /// Deletes one collection alias.
    pub async fn delete_collection_alias(&self, alias: &CollectionName) -> TypesenseResult<()> {
        self.delete_collection_alias_impl(alias).await
    }

    /// Upserts one document into a collection.
    ///
    /// The document body must contain an `id` field that Typesense uses for identity.
    /// The encoded document must fit in 64 MiB.
    pub async fn upsert_document<T>(
        &self,
        collection: &CollectionName,
        document: &T,
    ) -> TypesenseResult<()>
    where
        T: serde::Serialize + ?Sized,
    {
        self.upsert_document_impl(collection, super::request_body::encode(document)?)
            .await
    }

    /// Fetches one document by its validated identifier.
    pub async fn get_document<T>(
        &self,
        collection: &CollectionName,
        document_id: &DocumentId,
    ) -> TypesenseResult<T>
    where
        T: DeserializeOwned,
    {
        self.get_document_impl::<T>(collection, document_id).await
    }

    /// Deletes one document from a collection.
    pub async fn delete_document(
        &self,
        collection: &CollectionName,
        document_id: &DocumentId,
    ) -> TypesenseResult<()> {
        self.delete_document_impl(collection, document_id).await
    }
}
