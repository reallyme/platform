// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

#![allow(clippy::expect_used, clippy::unwrap_used)]

use std::time::Duration;

use reallyme_typesense_kit::{
    CollectionField, CollectionName, CollectionSchema, CollectionSchemaCompatibilityError,
    ConnectorBuildError, DocumentId, FieldKind, ImportAction, ImportBatch, MultiSearchRequest,
    MultiSearchRequestItem, PageSize, SearchDocument, SearchFieldName, SearchFields, SearchFilter,
    SearchQuery, SearchRequest, TextFilterValue, TypesenseClient, TypesenseConfig,
    TypesenseConfigError, TypesenseConnector, TypesenseEndpoint, TypesenseError, TypesenseResult,
};
use secrecy::SecretString;
use serde::{Deserialize, Serialize};
use thiserror::Error;

const DEFAULT_INTEGRATION_ENDPOINT: &str = "http://127.0.0.1:8108";
const INTEGRATION_ENDPOINT_ENV: &str = "REALLYME_TYPESENSE_INTEGRATION_ENDPOINT";
const INTEGRATION_API_KEY_ENV: &str = "REALLYME_TYPESENSE_INTEGRATION_API_KEY";
const INTEGRATION_COLLECTION: &str = "platform_typesense_30_integration";

#[derive(Debug, Error)]
enum IntegrationTestError {
    #[error("invalid integration test configuration")]
    Config(#[from] TypesenseConfigError),
    #[error("failed to build integration test connector")]
    Connector(#[from] ConnectorBuildError),
    #[error("typesense integration request failed")]
    Request(#[from] TypesenseError),
    #[error("typesense collection response violated the integration contract")]
    CollectionContract,
    #[error("typesense import response violated the integration contract")]
    ImportContract,
    #[error("typesense search response violated the integration contract")]
    SearchContract,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
struct IntegrationDocument {
    id: DocumentId,
    title: String,
}

impl SearchDocument for IntegrationDocument {
    fn document_id(&self) -> &DocumentId {
        &self.id
    }
}

#[tokio::test]
#[ignore = "requires a reachable Typesense server"]
async fn connector_exercises_typesense_30_collection_import_and_search()
-> Result<(), IntegrationTestError> {
    let endpoint = match std::env::var(INTEGRATION_ENDPOINT_ENV) {
        Ok(value) => value,
        Err(_) => DEFAULT_INTEGRATION_ENDPOINT.to_owned(),
    };
    let config = TypesenseConfig::new(
        TypesenseEndpoint::parse(endpoint)?,
        SecretString::new(
            std::env::var(INTEGRATION_API_KEY_ENV)
                .unwrap_or_else(|_| "xyz".to_owned())
                .into(),
        ),
        Duration::from_secs(2),
    )?
    .with_max_retries(0);
    let connector = TypesenseConnector::connect(config)?;
    let client = connector.client();
    let collection = CollectionName::parse(INTEGRATION_COLLECTION)?;

    let report = connector.health_report().await?;
    if !report.ready {
        return Err(IntegrationTestError::CollectionContract);
    }

    remove_stale_collection(client, &collection).await?;
    let exercise_result = exercise_collection_round_trip(client, &collection).await;
    let cleanup_result = client.delete_collection(&collection).await;

    match (exercise_result, cleanup_result) {
        (Err(error), _) => Err(error),
        (Ok(()), Err(error)) => Err(IntegrationTestError::Request(error)),
        (Ok(()), Ok(())) => Ok(()),
    }
}

async fn remove_stale_collection(
    client: &TypesenseClient,
    collection: &CollectionName,
) -> Result<(), IntegrationTestError> {
    match client.delete_collection(collection).await {
        Ok(()) => Ok(()),
        Err(TypesenseError::Upstream { status, .. }) if status == 404 => Ok(()),
        Err(error) => Err(IntegrationTestError::Request(error)),
    }
}

async fn exercise_collection_round_trip(
    client: &TypesenseClient,
    collection: &CollectionName,
) -> Result<(), IntegrationTestError> {
    let title_field = SearchFieldName::parse("title")?;
    let schema = CollectionSchema::new(
        collection.clone(),
        vec![CollectionField::new(title_field.clone(), FieldKind::String)],
        None,
    )?;
    let created = client.create_collection(&schema).await?;
    if created.name != *collection {
        return Err(IntegrationTestError::CollectionContract);
    }

    let document = IntegrationDocument {
        id: DocumentId::parse("typesense-30-document")?,
        title: "Platform compatibility probe".to_owned(),
    };
    let batch = ImportBatch::new(vec![document.clone()])?;
    let imported = client
        .import_documents(collection, ImportAction::Create, &batch)
        .await?;
    if imported.lines.len() != 1 || !imported.lines[0].success {
        return Err(IntegrationTestError::ImportContract);
    }

    let query = SearchQuery::parse("compatibility")?;
    let fields = SearchFields::new(vec![title_field.clone()])?;
    let page_size = PageSize::parse(1, PageSize::MAX_SEARCH_AS_YOU_TYPE)?;
    let request =
        SearchRequest::search_exact_match(&query, &fields, page_size, None, None).with_cache(false);
    let results = client
        .search::<IntegrationDocument>(collection, &request)
        .await?;
    if results.found != 1 || results.hits.len() != 1 || results.hits[0].document != document {
        return Err(IntegrationTestError::SearchContract);
    }

    verify_exact_text_lists(client, collection, &title_field, document).await?;
    verify_additive_schema_reconciliation(client, collection, title_field).await
}

async fn verify_additive_schema_reconciliation(
    client: &TypesenseClient,
    collection: &CollectionName,
    title: SearchFieldName,
) -> Result<(), IntegrationTestError> {
    let category = CollectionField::new(SearchFieldName::parse("category")?, FieldKind::String)
        .optional()
        .faceted();
    let desired = CollectionSchema::new(
        collection.clone(),
        vec![
            CollectionField::new(title.clone(), FieldKind::String),
            category.clone(),
        ],
        None,
    )?;
    let current = client.get_collection(collection).await?;
    let Ok(missing) = desired.additive_fields_missing_from(&current) else {
        return Err(IntegrationTestError::CollectionContract);
    };
    if missing.as_slice() != [&category] {
        return Err(IntegrationTestError::CollectionContract);
    }

    let patch = CollectionSchema::new(
        collection.clone(),
        missing.into_iter().cloned().collect(),
        None,
    )?;
    let updated = client.update_collection(collection, &patch).await?;
    if !matches!(desired.additive_fields_missing_from(&updated), Ok(fields) if fields.is_empty()) {
        return Err(IntegrationTestError::CollectionContract);
    }

    let incompatible = CollectionSchema::new(
        collection.clone(),
        vec![CollectionField::new(title, FieldKind::Int64)],
        None,
    )?;
    if !matches!(
        incompatible.additive_fields_missing_from(&updated),
        Err(CollectionSchemaCompatibilityError::FieldKindMismatch)
    ) {
        return Err(IntegrationTestError::CollectionContract);
    }

    Ok(())
}

async fn verify_exact_text_lists(
    client: &TypesenseClient,
    collection: &CollectionName,
    title_field: &SearchFieldName,
    first: IntegrationDocument,
) -> Result<(), IntegrationTestError> {
    let second = IntegrationDocument {
        id: DocumentId::parse("typesense-30-list-member")?,
        title: "Compatibility, sample (north)".to_owned(),
    };
    let third = IntegrationDocument {
        id: DocumentId::parse("typesense-30-list-nonmember")?,
        title: "Compatibility, sample (north) extended".to_owned(),
    };
    let batch = ImportBatch::new(vec![second.clone(), third.clone()])?;
    let imported = client
        .import_documents(collection, ImportAction::Create, &batch)
        .await?;
    if imported.lines.len() != 2 || imported.lines.iter().any(|line| !line.success) {
        return Err(IntegrationTestError::ImportContract);
    }

    let query = SearchQuery::parse("compatibility")?;
    let query_by = SearchFields::new(vec![title_field.clone()])?;
    let page_size = PageSize::parse(3, PageSize::MAX_SEARCH_AS_YOU_TYPE)?;
    let values = [
        TextFilterValue::parse(&first.title)?,
        TextFilterValue::parse(&second.title)?,
    ];
    let include = SearchFilter::exact_text_in(title_field, &values)?;
    let exclude = SearchFilter::exact_text_not_in(title_field, &values)?;
    let combined = include.clone().and(SearchFilter::exact_text_not_in(
        title_field,
        &[TextFilterValue::parse(&second.title)?],
    )?)?;
    for (filter, expected) in [
        (include, &[&first, &second][..]),
        (exclude, &[&third][..]),
        (combined, &[&first][..]),
    ] {
        let request =
            SearchRequest::search_exact_match(&query, &query_by, page_size, None, Some(&filter))
                .with_cache(false);
        let results = client
            .search::<IntegrationDocument>(collection, &request)
            .await?;
        if results.hits.len() != expected.len()
            || !expected
                .iter()
                .all(|document| results.hits.iter().any(|hit| &hit.document == *document))
        {
            return Err(IntegrationTestError::SearchContract);
        }
    }

    // Put the indexed values at the end so a truncated list changes the result.
    let padding = "unindexed".repeat(23);
    let mut allowed = (2..SearchFilter::MAX_TEXT_LIST_VALUES)
        .map(|index| TextFilterValue::parse(format!("candidate {index} {padding}")))
        .collect::<TypesenseResult<Vec<_>>>()?;
    let mut denied = allowed.clone();
    denied.push(TextFilterValue::parse("another unindexed value")?);
    denied.push(TextFilterValue::parse(&second.title)?);
    allowed.extend(values);
    let filter = SearchFilter::exact_text_in(title_field, &allowed)?
        .and(SearchFilter::exact_text_not_in(title_field, &denied)?)?;
    let request =
        SearchRequest::search_exact_match(&query, &query_by, page_size, None, Some(&filter))
            .with_cache(false);
    let item = MultiSearchRequestItem::from_request(collection, &request);
    let response = client
        .multi_search(&MultiSearchRequest::new(vec![item])?)
        .await?;
    let [result] = response.results.as_slice() else {
        return Err(IntegrationTestError::SearchContract);
    };
    let [hit] = result.hits.as_slice() else {
        return Err(IntegrationTestError::SearchContract);
    };
    if hit.document.get("id").and_then(serde_json::Value::as_str) != Some(first.id.as_str()) {
        return Err(IntegrationTestError::SearchContract);
    }

    Ok(())
}
