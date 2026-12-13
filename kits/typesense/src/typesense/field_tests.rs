// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use super::{
    SearchFieldName, SearchFields, SearchProjectionErrorReason, SearchProjectionFields,
    SearchQueryWeights,
};
use crate::typesense::{TypesenseError, TypesenseRequestReason, TypesenseResult};
use std::num::NonZeroU8;

#[test]
fn accepts_safe_field_name() {
    let field = SearchFieldName::parse("profile.handle");

    assert!(matches!(field, Ok(ref value) if value.as_str() == "profile.handle"));
}

#[test]
fn rejects_invalid_field_name() {
    let field = SearchFieldName::parse("profile(handle)");

    assert!(matches!(
        field,
        Err(TypesenseError::InvalidRequest {
            reason: TypesenseRequestReason::InvalidSearchFieldName
        })
    ));
}

#[test]
fn rejects_empty_query_field_list() {
    let fields = SearchFields::new(Vec::new());

    assert!(matches!(
        fields,
        Err(TypesenseError::InvalidRequest {
            reason: TypesenseRequestReason::EmptyQueryFields
        })
    ));
}

#[test]
fn rejects_query_field_list_above_bound() -> TypesenseResult<()> {
    let fields = (0..=SearchFields::MAX_FIELDS)
        .map(|index| SearchFieldName::parse(format!("field_{index}")))
        .collect::<TypesenseResult<Vec<_>>>()?;

    let fields = SearchFields::new(fields);

    assert!(matches!(
        fields,
        Err(TypesenseError::InvalidRequest {
            reason: TypesenseRequestReason::TooManyQueryFields
        })
    ));
    Ok(())
}

#[test]
fn projection_supports_128_fields_without_relaxing_query_bound() -> TypesenseResult<()> {
    let fields = (0..128)
        .map(|index| SearchFieldName::parse(format!("field_{index}")))
        .collect::<TypesenseResult<Vec<_>>>()?;
    let projection = SearchProjectionFields::new(&fields).expect("128 fields fit in a projection");

    assert!(
        projection
            .as_str()
            .split(',')
            .eq(fields.iter().map(SearchFieldName::as_str))
    );
    assert_eq!(SearchFields::MAX_FIELDS, 8);
    assert!(matches!(
        SearchFields::new(fields),
        Err(TypesenseError::InvalidRequest {
            reason: TypesenseRequestReason::TooManyQueryFields
        })
    ));
    Ok(())
}

#[test]
fn projection_rejects_empty_and_oversized_field_lists() -> TypesenseResult<()> {
    assert!(matches!(
        SearchProjectionFields::new(&[]),
        Err(SearchProjectionErrorReason::EmptyFields)
    ));

    let fields = vec![SearchFieldName::parse("field")?; SearchProjectionFields::MAX_FIELDS + 1];
    assert!(matches!(
        SearchProjectionFields::new(&fields),
        Err(SearchProjectionErrorReason::TooManyFields)
    ));
    Ok(())
}

#[test]
fn projection_byte_limit_counts_field_names_and_separators() -> TypesenseResult<()> {
    let max_bytes = SearchProjectionFields::MAX_PARAMETER_BYTES;
    let shorter = SearchFieldName::parse("a".repeat(max_bytes - 2))?;
    let longer = SearchFieldName::parse("a".repeat(max_bytes - 1))?;
    let last = SearchFieldName::parse("b")?;

    let projection = SearchProjectionFields::new(&[shorter, last.clone()])
        .expect("projection fits at the byte limit");
    assert_eq!(projection.as_str().len(), max_bytes);
    assert!(matches!(
        SearchProjectionFields::new(&[longer, last]),
        Err(SearchProjectionErrorReason::ParameterTooLong)
    ));
    Ok(())
}

#[test]
fn query_weights_require_one_positive_weight_per_field() -> TypesenseResult<()> {
    let fields = SearchFields::new(vec![
        SearchFieldName::parse("name")?,
        SearchFieldName::parse("description")?,
    ])?;
    let first = NonZeroU8::new(3).expect("positive test weight");
    let second = NonZeroU8::new(1).expect("positive test weight");
    let weights = SearchQueryWeights::new(&fields, vec![first, second])?;
    assert_eq!(weights.as_str(), "3,1");

    assert!(matches!(
        SearchQueryWeights::new(&fields, vec![first]),
        Err(TypesenseError::InvalidRequest {
            reason: TypesenseRequestReason::InvalidQueryWeights
        })
    ));
    Ok(())
}
