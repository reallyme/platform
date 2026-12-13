// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Read-only compatibility checks for additive collection schema updates.

use std::collections::{BTreeMap, BTreeSet};

use thiserror::Error;

use super::{CollectionField, CollectionSchema};

/// Reason a collection's schema cannot be reconciled by adding missing fields.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
#[non_exhaustive]
pub enum CollectionSchemaCompatibilityError {
    /// The schemas refer to different physical collections.
    #[error("collection names differ")]
    CollectionNameMismatch,
    /// The configured default sort fields differ.
    #[error("collection default sorting fields differ")]
    DefaultSortingFieldMismatch,
    /// The desired schema has no fields to reconcile.
    #[error("desired collection schema has no fields")]
    EmptyDesiredSchema,
    /// At least one schema exceeds the reconciliation field limit.
    #[error("collection schema exceeds the reconciliation field limit")]
    TooManyFields,
    /// The desired schema declares a field more than once.
    #[error("desired collection schema contains a duplicate field")]
    DuplicateDesiredField,
    /// The current schema reports a field more than once.
    #[error("current collection schema contains a duplicate field")]
    DuplicateCurrentField,
    /// An existing field uses a different kind.
    #[error("collection field kinds differ")]
    FieldKindMismatch,
    /// An existing field uses a different optionality setting.
    #[error("collection field optionality differs")]
    FieldOptionalityMismatch,
    /// An existing field uses a different facet setting.
    #[error("collection field facet settings differ")]
    FieldFacetMismatch,
    /// An existing field lacks a required sort index.
    #[error("collection field lacks a required sort index")]
    RequiredSortingUnavailable,
    /// An existing field uses a different fixed vector dimension count.
    #[error("collection field vector dimensions differ")]
    VectorDimensionsMismatch,
}

impl CollectionSchema {
    /// Maximum fields per schema accepted for an additive compatibility check.
    pub const MAX_RECONCILIATION_FIELDS: usize = 4_096;

    /// Compares this desired schema to a current schema for the same collection.
    ///
    /// Returns missing fields in desired order. The comparison covers the
    /// modeled field kind, optionality, faceting, sorting, and vector dimensions.
    /// Additional sort support is allowed because Typesense can supply a sort
    /// index by default for a field kind. Aliases, extra current fields, and
    /// unmodeled server settings such as `index` are outside this comparison.
    /// The server validates stored documents when applying field changes.
    pub fn additive_fields_missing_from(
        &self,
        current: &Self,
    ) -> Result<Vec<&CollectionField>, CollectionSchemaCompatibilityError> {
        if self.name != current.name {
            return Err(CollectionSchemaCompatibilityError::CollectionNameMismatch);
        }
        if self.default_sorting_field != current.default_sorting_field {
            return Err(CollectionSchemaCompatibilityError::DefaultSortingFieldMismatch);
        }
        if self.fields.is_empty() {
            return Err(CollectionSchemaCompatibilityError::EmptyDesiredSchema);
        }
        if self.fields.len() > Self::MAX_RECONCILIATION_FIELDS
            || current.fields.len() > Self::MAX_RECONCILIATION_FIELDS
        {
            return Err(CollectionSchemaCompatibilityError::TooManyFields);
        }

        // Index borrowed names so upstream schema size cannot drive a quadratic
        // scan. Reject ambiguous definitions before any patch can be planned.
        let mut current_by_name = BTreeMap::new();
        for field in &current.fields {
            if current_by_name.insert(&field.name, field).is_some() {
                return Err(CollectionSchemaCompatibilityError::DuplicateCurrentField);
            }
        }
        let mut desired_names = BTreeSet::new();
        let mut missing = Vec::new();
        for desired_field in &self.fields {
            if !desired_names.insert(&desired_field.name) {
                return Err(CollectionSchemaCompatibilityError::DuplicateDesiredField);
            }
            match current_by_name.get(&desired_field.name) {
                Some(current_field) => check_field_compatibility(desired_field, current_field)?,
                None => missing.push(desired_field),
            }
        }
        Ok(missing)
    }
}

fn check_field_compatibility(
    desired: &CollectionField,
    current: &CollectionField,
) -> Result<(), CollectionSchemaCompatibilityError> {
    if desired.kind != current.kind {
        return Err(CollectionSchemaCompatibilityError::FieldKindMismatch);
    }
    if desired.optional != current.optional {
        return Err(CollectionSchemaCompatibilityError::FieldOptionalityMismatch);
    }
    if desired.facet != current.facet {
        return Err(CollectionSchemaCompatibilityError::FieldFacetMismatch);
    }
    if desired.sort && !current.sort {
        return Err(CollectionSchemaCompatibilityError::RequiredSortingUnavailable);
    }
    if desired.num_dim != current.num_dim {
        return Err(CollectionSchemaCompatibilityError::VectorDimensionsMismatch);
    }
    Ok(())
}

#[cfg(test)]
#[path = "compatibility_tests.rs"]
mod tests;
