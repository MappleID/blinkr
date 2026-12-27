use std::cmp::Reverse;

use fuzzy_matcher::{FuzzyMatcher, skim::SkimMatcherV2};

use crate::types::AppEntry;

/// Returns the indices of up to `limit` apps matching `query`, best first.
pub fn search(apps: &[AppEntry], query: &str, limit: usize) -> Vec<usize> {
    if query.is_empty() {
        return (0..apps.len().min(limit)).collect();
    }

    let matcher = SkimMatcherV2::default().ignore_case();
    let mut matches: Vec<_> = apps
        .iter()
        .enumerate()
        .filter_map(|(index, app)| {
            let score = matcher.fuzzy_match(&app.name, query)?;
            Some((Reverse(score), app.name.to_lowercase(), index))
        })
        .collect();
    matches.sort_unstable();
    matches
        .into_iter()
        .take(limit)
        .map(|(_, _, index)| index)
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

        assert_eq!(search(&apps, "note", 8).first(), Some(&1));
    }

    #[test]
    fn ignores_case() {
        let apps = apps(&["notepad"]);

        assert_eq!(search(&apps, "NotePad", 8), [0]);
    }

    #[test]
    fn breaks_ties_by_name() {
        let apps = apps(&["Tool b", "Tool c", "Tool a"]);

        assert_eq!(search(&apps, "tool", 8), [2, 0, 1]);
        assert_eq!(search(&apps, "tool", 2), [2, 0]);
    }

    #[test]
    fn empty_query_returns_the_first_apps() {
        let apps = apps(&["a", "b", "c"]);

        assert_eq!(search(&apps, "", 2), [0, 1]);
        assert_eq!(search(&apps, "", 8), [0, 1, 2]);
    }

    #[test]
    fn no_match_returns_nothing() {
        let apps = apps(&["Notepad", "Paint"]);

        assert!(search(&apps, "zzz", 8).is_empty());
    }
}
