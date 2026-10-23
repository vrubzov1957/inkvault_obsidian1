use inkvault_search_index::SearchOptions;
use inkvault_search_index::query::{
    literal_fts_query, literal_fts_query_with_options, terms_with_options,
};

#[test]
fn user_input_is_quoted_not_interpreted_as_fts_syntax() {
    assert_eq!(
        literal_fts_query("rust \"fast\" editor")
            .expect("query")
            .as_deref(),
        Some("\"rust\" AND \"\"\"fast\"\"\" AND (\"editor\" OR \"editor\"*)")
    );
    assert_eq!(literal_fts_query("   ").expect("query"), None);
}

#[test]
fn only_host_generated_last_token_prefix_can_be_an_operator() {
    assert_eq!(
        literal_fts_query("rust archi").expect("query").as_deref(),
        Some("\"rust\" AND (\"archi\" OR \"archi\"*)")
    );
    assert_eq!(
        literal_fts_query("ab").expect("query").as_deref(),
        Some("\"ab\"")
    );
    let injected = literal_fts_query("rust OR title:*\"")
        .expect("query")
        .unwrap();
    assert!(injected.contains("\"OR\""));
    assert!(injected.contains("\"title:*\"\"\""));
    assert!(!injected.contains(" OR title:"));
}

#[test]
fn cyrillic_final_token_gets_host_generated_body_prefix_branch() {
    assert_eq!(
        literal_fts_query("Варса").expect("query").as_deref(),
        Some("(\"Варса\" OR \"Варса\"*)")
    );
}

#[test]
fn whole_word_disables_body_prefix_branch() {
    assert_eq!(
        literal_fts_query_with_options(
            "Варса",
            &SearchOptions {
                whole_word: true,
                ..SearchOptions::default()
            }
        )
        .expect("query")
        .as_deref(),
        Some("\"Варса\"")
    );
}

/// Iteration 95, item 2: a leading `/` in the palette means "this exact phrase".
///
/// The assertion is on the *shape* the reader asked for, not on a substring: one quoted string
/// containing the spaces, which is FTS5's phrase query, and no `AND`, because `AND` is what the loose
/// mode produces and what makes the words independent of each other.
#[test]
fn a_phrase_is_one_quoted_string_with_no_prefix_and_no_and() {
    let phrase = SearchOptions {
        phrase: true,
        ..SearchOptions::default()
    };
    assert_eq!(
        literal_fts_query_with_options("alpha beta", &phrase)
            .expect("query")
            .as_deref(),
        Some("\"alpha beta\"")
    );
    // The trailing prefix branch of the loose query is exactly what a phrase must not have.
    let loose = literal_fts_query_with_options("alpha beta", &SearchOptions::default())
        .expect("query")
        .expect("query");
    assert!(loose.contains(" AND "), "{loose}");
    // A quote in the reader's text is still escaped by doubling, inside the phrase.
    assert_eq!(
        literal_fts_query_with_options("alpha \"beta\"", &phrase)
            .expect("query")
            .as_deref(),
        Some("\"alpha \"\"beta\"\"\"")
    );
    // Whitespace alone is no phrase at all.
    assert_eq!(
        literal_fts_query_with_options("   ", &phrase).expect("query"),
        None
    );
}

/// The terms a hit carries are what the UI highlights, so a phrase must arrive as one term.
#[test]
fn a_phrase_travels_as_one_term_and_loose_text_as_many() {
    let phrase = SearchOptions {
        phrase: true,
        ..SearchOptions::default()
    };
    assert_eq!(
        terms_with_options("alpha beta", &phrase),
        vec!["alpha beta"]
    );
    assert_eq!(terms_with_options("  ", &phrase), Vec::<String>::new());
    assert_eq!(
        terms_with_options("alpha beta", &SearchOptions::default()),
        vec!["alpha", "beta"]
    );
}

#[test]
fn refuses_queries_over_512_bytes() {
    assert!(literal_fts_query(&"я".repeat(257)).is_err());
}

#[test]
fn locate_current_match_returns_first_current_source_occurrence() {
    use inkvault_search_index::query::locate_current_match;

    let source = "alpha before\nneedle here\nneedle later\n";
    let terms = vec!["needle".to_owned()];
    assert_eq!(locate_current_match(source, &terms), Some(13..19));
}

#[test]
fn locate_current_match_falls_back_to_case_insensitive_source_search() {
    use inkvault_search_index::query::locate_current_match;

    let source = "Heading Needle\n";
    let terms = vec!["needle".to_owned()];
    assert_eq!(locate_current_match(source, &terms), Some(8..14));
}

#[test]
fn locate_current_match_prefers_earliest_current_occurrence_across_terms() {
    use inkvault_search_index::query::locate_current_match;

    let source = "beta appears first, then alpha";
    let terms = vec!["alpha".to_owned(), "beta".to_owned()];
    assert_eq!(locate_current_match(source, &terms), Some(0..4));
}
