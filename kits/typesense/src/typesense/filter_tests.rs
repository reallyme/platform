// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use super::{FilterValue, FiniteFilterFloat, SearchFilter, TextFilterValue};
use crate::typesense::{SearchFieldName, TypesenseError, TypesenseRequestReason, TypesenseResult};

#[test]
fn rejects_invalid_text_filter_value() {
    let value = TextFilterValue::parse("bad`value");

    assert!(matches!(
        value,
        Err(TypesenseError::InvalidRequest {
            reason: TypesenseRequestReason::InvalidFilterValue
        })
    ));
}

#[test]
fn builds_exact_text_filter() -> TypesenseResult<()> {
    let field = SearchFieldName::parse("visibility")?;
    let value = TextFilterValue::parse("public")?;

    let filter = SearchFilter::exact(field, FilterValue::Text(value));

    assert_eq!(filter.to_filter_by_parameter(), "visibility:=`public`");
    Ok(())
}

#[test]
fn text_lists_quote_each_literal_and_compose_with_other_filters() -> TypesenseResult<()> {
    let domain = SearchFieldName::parse("domain")?;
    let allowed = [
        TextFilterValue::parse("example.net")?,
        TextFilterValue::parse("Café, [north] && (south)")?,
    ];
    let denied = [
        TextFilterValue::parse("bad.example.net")?,
        TextFilterValue::parse("blue || green")?,
    ];
    let filter = SearchFilter::exact_text_in(&domain, &allowed)?
        .and(SearchFilter::exact_text_not_in(&domain, &denied)?)?;

    assert_eq!(
        filter.to_filter_by_parameter(),
        "(domain:=[`example.net`,`Café, [north] && (south)`]) && \
         (domain:!=[`bad.example.net`,`blue || green`])"
    );
    Ok(())
}

#[test]
fn text_lists_fit_128_maximum_length_values_under_the_tree_bound() -> TypesenseResult<()> {
    let field = SearchFieldName::parse("domain")?;
    let value = TextFilterValue::parse("x".repeat(256))?;
    let values = vec![value; SearchFilter::MAX_TEXT_LIST_VALUES];
    assert_eq!(values.len(), 128);
    let mut combined = SearchFilter::exact_text_in(&field, &values)?
        .and(SearchFilter::exact_text_not_in(&field, &values)?)?;
    let parameter = combined.to_filter_by_parameter();
    assert_eq!(parameter.matches('`').count(), 512);

    // Doubling the two leaves four times produces 32 leaves and 31 Boolean
    // nodes while staying well within the separate depth limit.
    for _ in 0..4 {
        combined = combined.clone().and(combined)?;
    }
    assert_invalid_filter(combined.or(SearchFilter::exact(field, FilterValue::Bool(true))));
    Ok(())
}

#[test]
fn text_lists_reject_bad_counts_and_unrepresentable_literals() -> TypesenseResult<()> {
    let field = SearchFieldName::parse("domain")?;
    let oversized =
        vec![TextFilterValue::parse("example.net")?; SearchFilter::MAX_TEXT_LIST_VALUES + 1];
    for predicate in [SearchFilter::exact_text_in, SearchFilter::exact_text_not_in] {
        assert_invalid_filter(predicate(&field, &[]));
        assert_invalid_filter(predicate(&field, &oversized));
        for raw in [
            "*",
            "prefix*",
            "terminal\\",
            "\"phrase\"",
            " trailing",
            "trailing ",
        ] {
            assert_invalid_filter(predicate(&field, &[TextFilterValue::parse(raw)?]));
        }
    }
    Ok(())
}

#[test]
fn text_list_byte_limit_includes_literal_quotes_and_clause_syntax() -> TypesenseResult<()> {
    let field_length = SearchFilter::MAX_TEXT_LIST_BYTES
        .checked_sub(":=[`x`,`y`]".len())
        .expect("limit can fit the clause syntax");
    let field = SearchFieldName::parse("f".repeat(field_length))?;
    let values = [TextFilterValue::parse("x")?, TextFilterValue::parse("y")?];
    let exact = SearchFilter::exact_text_in(&field, &values)?;
    assert_eq!(
        exact.to_filter_by_parameter().len(),
        SearchFilter::MAX_TEXT_LIST_BYTES
    );
    assert_invalid_filter(SearchFilter::exact_text_not_in(&field, &values));
    Ok(())
}

fn assert_invalid_filter(result: TypesenseResult<SearchFilter>) {
    assert!(matches!(
        result,
        Err(TypesenseError::InvalidRequest {
            reason: TypesenseRequestReason::InvalidFilterValue
        })
    ));
}

#[test]
fn builds_inequality_range_and_geo_filters() -> TypesenseResult<()> {
    let excluded = SearchFilter::not_exact(
        SearchFieldName::parse("domain")?,
        FilterValue::Text(TextFilterValue::parse("example.com")?),
    );
    let recent =
        SearchFilter::greater_than_or_equal(SearchFieldName::parse("published_at")?, 1_700_000_000);
    let nearby = SearchFilter::within_radius_meters(
        SearchFieldName::parse("location")?,
        35.8989,
        14.5146,
        2_500,
    )?;

    let filter = excluded.and(recent)?.and(nearby)?;
    assert_eq!(
        filter.to_filter_by_parameter(),
        "((domain:!=`example.com`) && (published_at:>=1700000000)) && (location:(35.8989,14.5146,2.5 km))"
    );
    Ok(())
}

#[test]
fn rejects_non_finite_float_and_excessive_filter_depth() -> TypesenseResult<()> {
    for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(matches!(
            FiniteFilterFloat::new(value),
            Err(TypesenseError::InvalidRequest {
                reason: TypesenseRequestReason::InvalidFilterValue
            })
        ));
    }
    let field = SearchFieldName::parse("score")?;
    let finite = FiniteFilterFloat::new(1.5)?;
    let mut filter = SearchFilter::exact(field.clone(), FilterValue::Float(finite));
    for _ in 1..16 {
        filter = filter.and(SearchFilter::exact(field.clone(), FilterValue::Bool(true)))?;
    }
    assert!(matches!(
        filter.and(SearchFilter::exact(field, FilterValue::Bool(true))),
        Err(TypesenseError::InvalidRequest {
            reason: TypesenseRequestReason::InvalidFilterValue
        })
    ));
    Ok(())
}

#[test]
fn rejects_invalid_geo_radius_values() -> TypesenseResult<()> {
    let field = SearchFieldName::parse("location")?;
    assert!(SearchFilter::within_radius_meters(field.clone(), 91.0, 0.0, 1).is_err());
    assert!(SearchFilter::within_radius_meters(field, 0.0, 0.0, 0).is_err());
    Ok(())
}
