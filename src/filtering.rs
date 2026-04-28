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

    let tokens: Vec<&str> = q.split_whitespace().filter(|t| !t.is_empty()).collect();
    let latinish = q
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, ' ' | '-' | '_' | '.'));

    let mut ranked: Vec<(usize, MatchRank)> = entries
        .iter()
        .enumerate()
        .filter_map(|(i, e)| {
            let hay = normalize(&e.search_blob);
            let disp = normalize(&e.display);

            // For each query token, require a match. Prefer direct substring matches
            // (more predictable), and only allow fuzzy matching against the visible label.
            let mut score_total: i64 = 0;
            let mut any_fuzzy = false;

            for &t in &tokens {
                if let Some(pos) = disp.find(t) {
                    // Strongest signal: visible label contains token.
                    score_total += 50_000 - pos as i64;
                    continue;
                }

                if let Some(pos) = hay.find(t) {
                    // Weaker: extra search text contains token.
                    score_total += 10_000 - pos as i64;
                    continue;
                }

                if latinish
                    && let Some(s) = matcher.fuzzy_match(&disp, t)
                {
                    // Guard against very loose matches on short tokens.
                    let min = (t.chars().count() as i64) * 10;
                    if s >= min {
                        any_fuzzy = true;
                        score_total += s;
                        continue;
                    }
                }

                return None;
            }

            // Skim often returns no match for CJK-only queries; use literal substring on
            // search text and visible label (same idea as rofi/wofi substring search).
            Some((
                i,
                MatchRank {
                    fuzzy: any_fuzzy,
                    score: score_total,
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
