use inkvault_search_index::query::literal_fts_query;

#[test]
fn user_input_is_quoted_not_interpreted_as_fts_syntax() {
    assert_eq!(
        literal_fts_query("rust \"fast\" editor")
            .expect("query")
            .as_deref(),
        Some("\"rust\" AND \"\"\"fast\"\"\" AND \"editor\"")
    );
    assert_eq!(literal_fts_query("   ").expect("query"), None);
}

#[test]
fn refuses_queries_over_512_bytes() {
    assert!(literal_fts_query(&"я".repeat(257)).is_err());
}
