use std::{cmp::Reverse, path::PathBuf};

use fuzzy_matcher::{FuzzyMatcher, skim::SkimMatcherV2};

use crate::types::AppEntry;

/// Added to the score of a recently launched app: about what separates a match
/// at the start of a name from one at the start of a later word, and half of
/// what one matched character earns, so a clearly better match still wins.
const RECENT_BOOST: i64 = 8;

/// Returns the indices of up to `limit` apps matching `query`, best first.
/// `recents` are paths, most recently launched first.
pub fn search(apps: &[AppEntry], query: &str, recents: &[PathBuf], limit: usize) -> Vec<usize> {
    if query.is_empty() {
        return (0..apps.len().min(limit)).collect();
    }

    let matcher = SkimMatcherV2::default().ignore_case();
    let mut matches: Vec<_> = apps
        .iter()
        .enumerate()
        .filter_map(|(index, app)| {
            let score = matcher.fuzzy_match(&app.name, query)?;
            let recency = recents.iter().position(|path| *path == app.path);
            let score = score + recency.map_or(0, |_| RECENT_BOOST);
            // Among equals, the more recent first, then by name.
            let recency = recency.unwrap_or(usize::MAX);
            Some((Reverse(score), recency, app.name.to_lowercase(), index))
        })
        .collect();
    matches.sort_unstable();
    matches
        .into_iter()
        .take(limit)
        .map(|(_, _, _, index)| index)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn apps(names: &[&str]) -> Vec<AppEntry> {
        names
            .iter()
            .map(|name| AppEntry {
                name: (*name).to_owned(),
                path: format!("{name}.lnk").into(),
            })
            .collect()
    }

    #[test]
    fn ranks_the_closer_match_first() {
        let apps = apps(&["Node Tools Package", "Notepad", "Paint"]);

        assert_eq!(search(&apps, "note", &[], 8).first(), Some(&1));
    }

    #[test]
    fn ignores_case() {
        let apps = apps(&["notepad"]);

        assert_eq!(search(&apps, "NotePad", &[], 8), [0]);
    }

    #[test]
    fn breaks_ties_by_name() {
        let apps = apps(&["Tool b", "Tool c", "Tool a"]);

        assert_eq!(search(&apps, "tool", &[], 8), [2, 0, 1]);
        assert_eq!(search(&apps, "tool", &[], 2), [2, 0]);
    }

    #[test]
    fn empty_query_returns_the_first_apps() {
        let apps = apps(&["a", "b", "c"]);

        assert_eq!(search(&apps, "", &[], 2), [0, 1]);
        assert_eq!(search(&apps, "", &[], 8), [0, 1, 2]);
    }

    #[test]
    fn no_match_returns_nothing() {
        let apps = apps(&["Notepad", "Paint"]);

        assert!(search(&apps, "zzz", &[], 8).is_empty());
    }

    fn recents(names: &[&str]) -> Vec<PathBuf> {
        names
            .iter()
            .map(|name| format!("{name}.lnk").into())
            .collect()
    }

    #[test]
    fn a_recent_app_wins_between_similar_matches() {
        let apps = apps(&["Steam", "Stellarium", "Settings"]);

        let by_score = search(&apps, "ste", &[], 8);
        assert_eq!(by_score.first(), Some(&0));
        assert_eq!(
            search(&apps, "ste", &recents(&["Stellarium"]), 8).first(),
            Some(&1)
        );
    }

    #[test]
    fn a_clearly_better_match_beats_a_recent_one() {
        let apps = apps(&["Node Tools Package", "Notepad"]);

        let found = search(&apps, "note", &recents(&["Node Tools Package"]), 8);
        assert_eq!(found.first(), Some(&1));
    }

    #[test]
    fn a_recent_app_can_outrank_a_slightly_higher_score() {
        let apps = apps(&["Code", "Visual Studio Code"]);

        assert_eq!(search(&apps, "code", &[], 8), [0, 1]);
        assert_eq!(
            search(&apps, "code", &recents(&["Visual Studio Code"]), 8),
            [1, 0]
        );
    }

    #[test]
    fn equal_matches_go_by_recency_and_others_stay_out() {
        let apps = apps(&["Tool a", "Tool b", "Tool c", "Paint"]);

        let found = search(&apps, "tool", &recents(&["Paint", "Tool c", "Tool b"]), 8);
        assert_eq!(found, [2, 1, 0]);
    }
}
