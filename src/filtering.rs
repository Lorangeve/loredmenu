//! Query normalization and fuzzy ranking.

use crate::model::Entry;
use fuzzy_matcher::skim::SkimMatcherV2;
use fuzzy_matcher::FuzzyMatcher;
use unicode_normalization::UnicodeNormalization;

fn normalize(s: &str) -> String {
    s.chars().nfkc().collect::<String>().to_lowercase()
}

#[derive(Clone, Copy)]
struct MatchRank {
    /// `true` when Skim fuzzy matched (Latin-oriented); `false` for substring / CJK literal match.
    fuzzy: bool,
    score: i64,
}

/// Indices into `entries` in best-match-first order.
pub fn filter_entries(query: &str, entries: &[Entry]) -> Vec<usize> {
    let matcher = SkimMatcherV2::default();
    let q = normalize(query);

    if q.is_empty() {
        return (0..entries.len()).collect();
    }

    let mut ranked: Vec<(usize, MatchRank)> = entries
        .iter()
        .enumerate()
        .filter_map(|(i, e)| {
            let hay = normalize(&e.search_blob);
            let disp = normalize(&e.display);

            if let Some(s) = matcher
                .fuzzy_match(&hay, &q)
                .or_else(|| matcher.fuzzy_match(&disp, &q))
            {
                return Some((
                    i,
                    MatchRank {
                        fuzzy: true,
                        score: s,
                    },
                ));
            }

            // Skim often returns no match for CJK-only queries; use literal substring on
            // search text and visible label (same idea as rofi/wofi substring search).
            let idx = hay
                .find(&q)
                .or_else(|| disp.find(&q))
                .map(|p| p as i64)?;
            Some((
                i,
                MatchRank {
                    fuzzy: false,
                    // Earlier hit is slightly better; keep below any real fuzzy score bucket via `fuzzy` flag.
                    score: -(idx + 1),
                },
            ))
        })
        .collect();

    ranked.sort_by(|a, b| {
        b.1.fuzzy
            .cmp(&a.1.fuzzy)
            .then_with(|| b.1.score.cmp(&a.1.score))
            .then_with(|| {
                entries[a.0]
                    .display
                    .to_lowercase()
                    .cmp(&entries[b.0].display.to_lowercase())
            })
    });

    ranked.into_iter().map(|(i, _)| i).collect()
}
