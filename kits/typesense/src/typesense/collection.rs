// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Collection names and schema request models.

use crate::typesense::{
    SearchFieldName, SortField, TypesenseError, TypesenseRequestReason, error::TypesenseResult,
    schema::FieldKind,
};

mod compatibility;
pub use compatibility::CollectionSchemaCompatibilityError;

include!("../generated/native/sdk_typesense_collection.rs");

impl CollectionName {
    fn parse_impl(raw: impl Into<String>) -> TypesenseResult<Self> {
        let value = raw.into();
        let trimmed = value.trim();
        let valid = !trimmed.is_empty()
            && trimmed.chars().all(|character| {
                character.is_ascii_alphanumeric() || matches!(character, '_' | '-')
            });

        if !valid {
            return Err(TypesenseError::InvalidRequest {
                reason: TypesenseRequestReason::InvalidCollectionName,
            });
        }

        Ok(Self(trimmed.to_owned()))
    }
}

include!("../generated/collection.rs");

impl CollectionSchema {
    /// Creates a collection schema with at least one field.
    pub fn new(
        name: CollectionName,
        fields: Vec<CollectionField>,
        default_sorting_field: Option<SortField>,
    ) -> TypesenseResult<Self> {
        if fields.is_empty() {
            return Err(TypesenseError::InvalidRequest {
                reason: TypesenseRequestReason::EmptyCollectionFields,
            });
        }

        Ok(Self {
            name,
            fields,
            default_sorting_field,
            alias: None,
        })
    }

    /// Attaches a logical alias for this physical collection schema.
    #[must_use]
    pub fn with_alias(mut self, alias: CollectionName) -> Self {
        self.alias = Some(alias);
        self
    }
}

// Geopoints require the implicit sort index. Omitting false lets the
// server select defaults while still allowing explicit string sorting.
const fn is_false(value: &bool) -> bool {
    !*value
}

impl CollectionField {
    /// Creates a field definition with conservative defaults.
    #[must_use]
    pub fn new(name: SearchFieldName, kind: FieldKind) -> Self {
        Self {
            name,
            kind,
            optional: false,
            facet: false,
            sort: false,
            num_dim: None,
        }
    }

    /// Marks a field as optional.
    #[must_use]
    pub fn optional(mut self) -> Self {
        self.optional = true;
        self
    }

    /// Marks a field as a facet field.
    #[must_use]
    pub fn faceted(mut self) -> Self {
        self.facet = true;
        self
    }

    /// Marks a field as sortable.
    #[must_use]
    pub fn sortable(mut self) -> Self {
        self.sort = true;
        self
    }

    /// Marks a float-array field as a fixed-dimension vector.
    ///
    /// Typesense schemas bind a vector field to one dimension count. Model
    /// migrations therefore require a new field or collection generation
    /// rather than silently reinterpreting stored vectors.
    pub fn with_vector_dimensions(mut self, dimensions: u32) -> TypesenseResult<Self> {
        const MAX_VECTOR_DIMENSIONS: u32 = 4_096;
        if self.kind != FieldKind::FloatArray
            || dimensions == 0
            || dimensions > MAX_VECTOR_DIMENSIONS
        {
            return Err(TypesenseError::InvalidRequest {
                reason: TypesenseRequestReason::InvalidVectorDimensions,
            });
        }
        self.num_dim = Some(dimensions);
        Ok(self)
    }
}

#[cfg(test)]
#[path = "collection_tests.rs"]
mod tests;

impl TryFrom<String> for CollectionName {
    type Error = TypesenseError;
    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::parse(value)
    }
}

#[cfg(test)]
#[path = "collection_deserialization_tests.rs"]
mod deserialization_tests;
