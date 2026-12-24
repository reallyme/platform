// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/typesense_sdk_typesense_collection.proto. Do not edit.

/// Validated Typesense collection name.
#[derive(
    Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize,
)]
#[serde(try_from = "String")]
pub struct CollectionName(String);

impl CollectionName {
    /// Parses a collection name accepted by this kit.
    pub fn parse(raw: impl Into<String>) -> TypesenseResult<Self> {
        Self::parse_impl(raw)
    }

    /// Returns the collection name as a string slice.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

type CollectionSchemaNewSignature = fn(
    CollectionName,
    Vec<CollectionField>,
    Option<SortField>,
) -> TypesenseResult<CollectionSchema>;
const _: CollectionSchemaNewSignature = CollectionSchema::new;

const _: fn(CollectionSchema, CollectionName) -> CollectionSchema = CollectionSchema::with_alias;

const _: fn(SearchFieldName, FieldKind) -> CollectionField = CollectionField::new;

const _: fn(CollectionField) -> CollectionField = CollectionField::optional;

const _: fn(CollectionField) -> CollectionField = CollectionField::faceted;

const _: fn(CollectionField) -> CollectionField = CollectionField::sortable;

const _: fn(CollectionField, u32) -> TypesenseResult<CollectionField> =
    CollectionField::with_vector_dimensions;
