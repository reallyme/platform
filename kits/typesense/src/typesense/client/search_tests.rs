// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use super::{MultiSearchRequest, MultiSearchRequestItem, MultiSearchResponse, SearchRequest};
use crate::typesense::{
    CollectionName, FilterValue, PageNumber, PageSize, SearchFieldName, SearchFields, SearchFilter,
    SearchProjectionFields, SearchQuery, TextFilterValue, TypesenseError, TypesenseRequestReason,
    TypesenseTransportReason, TypesenseUpstreamReason,
};

#[test]
fn search_projections_serialize_all_fields_for_single_and_multi_search() {
    let collection = CollectionName::parse("documents").expect("valid collection");
    let query = SearchQuery::parse("example").expect("valid query");
    let query_by = SearchFields::new(vec![
        SearchFieldName::parse("title").expect("valid query field"),
    ])
    .expect("valid query fields");
    let page_size = PageSize::parse(5, 10).expect("valid page size");
    let included = "id,title,summary,category,created_at,updated_at,author,language,rank";
    let excluded = "internal.one,internal.two,internal.three,internal.four,internal.five,\
                    internal.six,internal.seven,internal.eight,internal.nine";
    let parse_projection = |parameter: &str| {
        let fields = parameter
            .split(',')
            .map(SearchFieldName::parse)
            .collect::<Result<Vec<_>, _>>()
            .expect("valid projection fields");
        SearchProjectionFields::new(&fields).expect("valid projection")
    };
    let include_projection = parse_projection(included);
    let exclude_projection = parse_projection(excluded);
    let request = SearchRequest::search_exact_match(&query, &query_by, page_size, None, None)
        .with_include_projection(&include_projection)
        .with_exclude_projection(&exclude_projection);

    let http = build_search_get(&request);
    let params = http
        .url()
        .query_pairs()
        .collect::<std::collections::HashMap<_, _>>();
    assert_eq!(
        params.get("include_fields").map(AsRef::as_ref),
        Some(included)
    );
    assert_eq!(
        params.get("exclude_fields").map(AsRef::as_ref),
        Some(excluded)
    );
    assert_eq!(params.get("query_by").map(AsRef::as_ref), Some("title"));

    let multi = MultiSearchRequest::new(vec![MultiSearchRequestItem::from_request(
        &collection,
        &request,
    )])
    .expect("valid multi-search");
    let body = serde_json::to_value(&multi).expect("valid multi-search body");
    let item = &body["searches"][0];
    assert_eq!(item["include_fields"], included);
    assert_eq!(item["exclude_fields"], excluded);
    assert_eq!(item["query_by"], "title");
}

#[test]
fn text_lists_keep_the_same_wire_syntax_in_get_and_multi_search() -> Result<(), TypesenseError> {
    let collection = CollectionName::parse("documents")?;
    let query = SearchQuery::parse("example")?;
    let fields = SearchFields::new(vec![SearchFieldName::parse("title")?])?;
    let page_size = PageSize::parse(5, 10)?;
    let category = SearchFieldName::parse("category")?;
    let filter = SearchFilter::exact_text_in(
        &category,
        &[
            TextFilterValue::parse("Papers, [new]")?,
            TextFilterValue::parse("Notes")?,
        ],
    )?
    .and(SearchFilter::exact_text_not_in(
        &category,
        &[TextFilterValue::parse("Drafts")?],
    )?)?;
    let request =
        SearchRequest::search_exact_match(&query, &fields, page_size, None, Some(&filter));
    let expected = "(category:=[`Papers, [new]`,`Notes`]) && (category:!=[`Drafts`])";

    let http = build_search_get(&request);
    let (_, parameter) = http
        .url()
        .query_pairs()
        .find(|(key, _)| key == "filter_by")
        .expect("filter query parameter");
    assert_eq!(parameter, expected);

    let item = MultiSearchRequestItem::from_request(&collection, &request);
    let body = serde_json::to_value(MultiSearchRequest::new(vec![item])?)
        .expect("valid multi-search body");
    assert_eq!(body["searches"][0]["filter_by"], expected);
    Ok(())
}

#[test]
fn multi_search_body_carries_two_full_size_domain_lists() -> Result<(), TypesenseError> {
    let collection = CollectionName::parse("documents")?;
    let query = SearchQuery::parse("example")?;
    let fields = SearchFields::new(vec![SearchFieldName::parse("title")?])?;
    let page_size = PageSize::parse(5, 10)?;
    let domain = SearchFieldName::parse("domain")?;
    let labels = [
        "a".repeat(63),
        "b".repeat(63),
        "c".repeat(63),
        "d".repeat(61),
    ];
    let example = labels.join(".");
    let other_example = example.replace('a', "e");
    assert_eq!(example.len(), 253);
    let allowed = vec![TextFilterValue::parse(&example)?; 128];
    let denied = vec![TextFilterValue::parse(&other_example)?; 128];
    let filter = SearchFilter::exact(
        SearchFieldName::parse("tenant_id")?,
        FilterValue::Text(TextFilterValue::parse("tenant")?),
    )
    .and(SearchFilter::exact_text_in(&domain, &allowed)?)?
    .and(SearchFilter::exact_text_not_in(&domain, &denied)?)?
    .and(SearchFilter::less_than_or_equal(
        SearchFieldName::parse("safe_search")?,
        1,
    ))?
    .and(SearchFilter::greater_than_or_equal(
        SearchFieldName::parse("published_at")?,
        1_700_000_000,
    ))?
    .and(SearchFilter::exact(
        SearchFieldName::parse("language")?,
        FilterValue::Text(TextFilterValue::parse("en")?),
    ))?;
    let request =
        SearchRequest::search_exact_match(&query, &fields, page_size, None, Some(&filter));
    let item = MultiSearchRequestItem::from_request(&collection, &request);
    let body = serde_json::to_value(MultiSearchRequest::new(vec![item])?)
        .expect("valid multi-search body");
    let parameter = body["searches"][0]["filter_by"]
        .as_str()
        .expect("serialized filter");
    assert_eq!(parameter, filter.to_filter_by_parameter());
    assert_eq!(parameter.matches(&example).count(), 128);
    assert_eq!(parameter.matches(&other_example).count(), 128);
    Ok(())
}

fn build_search_get(request: &SearchRequest<'_>) -> reqwest::Request {
    let tls = crate::typesense::connector::tls_config(None).expect("test TLS configuration");
    reqwest::Client::builder()
        .tls_backend_preconfigured(tls)
        .build()
        .expect("test HTTP client")
        .get("http://127.0.0.1/collections/documents/documents/search")
        .query(request)
        .build()
        .expect("valid search request")
}

#[test]
fn multi_search_count_is_bounded_and_each_item_is_typed() {
    let collection = CollectionName::parse("documents").expect("valid collection");
    let query = SearchQuery::parse("example").expect("valid query");
    let field = SearchFieldName::parse("title").expect("valid field");
    let fields = SearchFields::new(vec![field]).expect("valid fields");
    let page_size = PageSize::parse(5, 10).expect("valid page size");
    assert!(matches!(
        MultiSearchRequest::new(Vec::new()),
        Err(TypesenseError::InvalidRequest {
            reason: TypesenseRequestReason::EmptyMultiSearch
        })
    ));
    let searches = (0..=MultiSearchRequest::MAX_SEARCHES)
        .map(|_| {
            MultiSearchRequestItem::new(
                &collection,
                &query,
                &fields,
                None,
                None,
                PageNumber::FIRST,
                page_size,
            )
        })
        .collect();
    assert!(matches!(
        MultiSearchRequest::new(searches),
        Err(TypesenseError::InvalidRequest {
            reason: TypesenseRequestReason::TooManyMultiSearches
        })
    ));
}

#[test]
fn multi_search_rejects_failed_or_missing_subsearches() {
    let failed: MultiSearchResponse =
        serde_json::from_str(r#"{"results":[{"code":403,"hits":[]}]}"#)
            .expect("valid wire response");
    assert!(matches!(
        failed.validate(1),
        Err(TypesenseError::Upstream {
            reason: TypesenseUpstreamReason::AuthorizationFailed,
            ..
        })
    ));
    let omitted: MultiSearchResponse =
        serde_json::from_str(r#"{"results":[]}"#).expect("valid wire response");
    assert!(matches!(
        omitted.validate(1),
        Err(TypesenseError::Transport {
            reason: TypesenseTransportReason::InvalidResponseBody
        })
    ));
    for body in [
        r#"{"results":[{"error":"upstream rejected query"}]}"#,
        r#"{"results":[{}]}"#,
    ] {
        let malformed: MultiSearchResponse =
            serde_json::from_str(body).expect("wire response should decode");
        assert!(matches!(
            malformed.validate(1),
            Err(TypesenseError::Transport {
                reason: TypesenseTransportReason::InvalidResponseBody
            })
        ));
    }
}
