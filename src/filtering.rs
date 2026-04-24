//! Query normalization and fuzzy ranking.

use crate::model::Entry;
use fuzzy_matcher::skim::SkimMatcherV2;
use fuzzy_matcher::FuzzyMatcher;
use unicode_normalization::UnicodeNormalization;

fn normalize(s: &str) -> String {
    s.chars().nfkc().collect::<String>().to_lowercase()
}

/// Indices into `entries` in best-match-first order.
pub fn filter_entries(query: &str, entries: &[Entry]) -> Vec<usize> {
    let matcher = SkimMatcherV2::default();
    let q = normalize(query);

    if q.is_empty() {
        return (0..entries.len()).collect();
    }

    let mut ranked: Vec<(usize, i64)> = entries
        .iter()
        .enumerate()
        .filter_map(|(i, e)| {
            let hay = normalize(&e.search_blob);
            matcher.fuzzy_match(&hay, &q).map(|score| (i, score))
        })
        .collect();

    ranked.sort_by(|a, b| {
        b.1.cmp(&a.1).then_with(|| {
            entries[a.0]
                .display
                .to_lowercase()
                .cmp(&entries[b.0].display.to_lowercase())
        })
    });

    ranked.into_iter().map(|(i, _)| i).collect()
}
