#[derive(Clone, Debug, Default, PartialEq)]
pub struct RankComponents {
    /// Search-index-normalized lexical relevance. Higher is better even though FTS5 BM25 itself
    /// uses the opposite numeric direction.
    pub lexical: Option<f32>,
    pub filename_exact: bool,
    pub title_exact: bool,
    pub path_component_exact: bool,
    pub coverage: Option<f32>,
}

impl RankComponents {
    #[must_use]
    pub fn from_fields(
        bm25: f64,
        file_name: &str,
        title: Option<&str>,
        relative_path: &str,
        terms: &[String],
    ) -> Self {
        let normalized_terms = terms
            .iter()
            .map(|term| term.to_lowercase())
            .collect::<Vec<_>>();
        let file_name_lower = file_name.to_lowercase();
        let file_stem_lower = file_name
            .rsplit_once('.')
            .map_or(file_name_lower.as_str(), |(stem, _)| stem)
            .to_lowercase();
        let title_lower = title.unwrap_or_default().to_lowercase();
        let components = relative_path
            .split('/')
            .map(str::to_lowercase)
            .collect::<Vec<_>>();
        let full_text = format!(
            "{file_name_lower}\n{title_lower}\n{}",
            relative_path.to_lowercase()
        );
        let covered = normalized_terms
            .iter()
            .filter(|term| full_text.contains(term.as_str()))
            .count();
        let coverage = (!normalized_terms.is_empty())
            .then_some(covered as f32 / normalized_terms.len() as f32);

        Self {
            lexical: Some((-bm25) as f32),
            filename_exact: normalized_terms
                .iter()
                .any(|term| term == &file_name_lower || term == &file_stem_lower),
            title_exact: !title_lower.is_empty()
                && normalized_terms.iter().any(|term| term == &title_lower),
            path_component_exact: normalized_terms
                .iter()
                .any(|term| components.iter().any(|component| component == term)),
            coverage,
        }
    }
}
