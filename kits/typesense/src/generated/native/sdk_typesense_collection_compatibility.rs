// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/typesense_sdk_typesense_collection_compatibility.proto. Do not edit.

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
    pub const MAX_RECONCILIATION_FIELDS: usize = 4096;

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
        self.additive_fields_missing_from_impl(current)
    }
}
