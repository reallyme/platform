// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Read-only compatibility checks for additive collection schema updates.

use std::collections::{BTreeMap, BTreeSet};

use thiserror::Error;

use super::{CollectionField, CollectionSchema};

include!("../../generated/native/sdk_typesense_collection_compatibility.rs");

impl CollectionSchema {
    fn additive_fields_missing_from_impl(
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
