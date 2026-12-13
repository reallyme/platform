// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use super::CollectionSchemaCompatibilityError as CompatibilityError;
use crate::typesense::{
    CollectionField, CollectionName, CollectionSchema, FieldKind, SearchFieldName, SortField,
    TypesenseResult,
};

fn field(name: &str, kind: FieldKind) -> TypesenseResult<CollectionField> {
    Ok(CollectionField::new(SearchFieldName::parse(name)?, kind))
}

fn schema(fields: Vec<CollectionField>) -> TypesenseResult<CollectionSchema> {
    CollectionSchema::new(CollectionName::parse("documents")?, fields, None)
}

#[test]
fn plans_only_missing_fields_in_desired_order() -> TypesenseResult<()> {
    let title = field("title", FieldKind::String)?;
    let date = field("published_at", FieldKind::Int64)?;
    let category = field("category", FieldKind::String)?.optional().faceted();
    let desired = schema(vec![title.clone(), date.clone(), category.clone()])?
        .with_alias(CollectionName::parse("search")?);
    let current = schema(vec![field("retired", FieldKind::String)?, title.sortable()])?;

    assert_eq!(
        desired.additive_fields_missing_from(&current),
        Ok(vec![&date, &category])
    );
    assert_eq!(desired.additive_fields_missing_from(&desired), Ok(vec![]));
    Ok(())
}

#[test]
fn refuses_to_plan_across_collection_or_default_sort_changes() -> TypesenseResult<()> {
    let desired = schema(vec![field("score", FieldKind::Int64)?])?;
    let mut current = desired.clone();
    current.name = CollectionName::parse("other_documents")?;
    assert_eq!(
        desired.additive_fields_missing_from(&current),
        Err(CompatibilityError::CollectionNameMismatch)
    );
    current.name = desired.name.clone();
    current.default_sorting_field = Some(SortField::parse("score")?);
    assert_eq!(
        desired.additive_fields_missing_from(&current),
        Err(CompatibilityError::DefaultSortingFieldMismatch)
    );
    Ok(())
}

#[test]
fn classifies_existing_field_mismatches() -> TypesenseResult<()> {
    let target = field("target", FieldKind::FloatArray)?.with_vector_dimensions(16)?;
    let desired = schema(vec![field("missing", FieldKind::String)?, target.clone()])?;
    let cases = [
        (
            field("target", FieldKind::String)?,
            CompatibilityError::FieldKindMismatch,
        ),
        (
            target.clone().optional(),
            CompatibilityError::FieldOptionalityMismatch,
        ),
        (
            target.clone().faceted(),
            CompatibilityError::FieldFacetMismatch,
        ),
        (
            target.clone().with_vector_dimensions(32)?,
            CompatibilityError::VectorDimensionsMismatch,
        ),
    ];
    for (stored, reason) in cases {
        assert_eq!(
            desired.additive_fields_missing_from(&schema(vec![stored])?),
            Err(reason)
        );
    }

    let sort_field = field("title", FieldKind::String)?;
    let desired = schema(vec![sort_field.clone().sortable()])?;
    assert_eq!(
        desired.additive_fields_missing_from(&schema(vec![sort_field])?),
        Err(CompatibilityError::RequiredSortingUnavailable)
    );
    Ok(())
}

#[test]
fn rejects_ambiguous_empty_and_oversized_schemas() -> TypesenseResult<()> {
    let title = field("title", FieldKind::String)?;
    let valid = schema(vec![title.clone()])?;
    let duplicate = schema(vec![title.clone(), title.clone()])?;
    assert_eq!(
        duplicate.additive_fields_missing_from(&valid),
        Err(CompatibilityError::DuplicateDesiredField)
    );
    assert_eq!(
        valid.additive_fields_missing_from(&duplicate),
        Err(CompatibilityError::DuplicateCurrentField)
    );

    let mut empty = valid.clone();
    empty.fields.clear();
    assert_eq!(
        empty.additive_fields_missing_from(&valid),
        Err(CompatibilityError::EmptyDesiredSchema)
    );
    assert_eq!(valid.additive_fields_missing_from(&empty), Ok(vec![&title]));

    let oversized = schema(vec![title; CollectionSchema::MAX_RECONCILIATION_FIELDS + 1])?;
    assert_eq!(
        valid.additive_fields_missing_from(&oversized),
        Err(CompatibilityError::TooManyFields)
    );
    assert_eq!(
        oversized.additive_fields_missing_from(&valid),
        Err(CompatibilityError::TooManyFields)
    );
    Ok(())
}
