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

fn paths(names: &[&str]) -> Vec<PathBuf> {
    names
        .iter()
        .map(|name| format!("{name}.lnk").into())
        .collect()
}

fn run(query: &str, mode: ListMode, show_extras: bool, recents: &[PathBuf]) -> Vec<usize> {
    let apps = apps(&["paint", "Uninstall x", "Calc", "notepad"]);
    let listing = Listing {
        query,
        mode,
        show_extras,
        recents,
        hide_windows_tools: false,
        hidden: &[],
    };
    build(&apps, &listing, 2, &FILTERS)
}

const FILTERS: Filters = Filters {
    is_extra: |name| name.starts_with("Uninstall"),
    is_windows_tool: |app| app.name == "notepad",
};

#[test]
fn tool_and_hidden_filters_apply_to_all_apps_only() {
    let apps = apps(&["paint", "Calc", "notepad"]);
    let hidden = paths(&["paint"]);
    let recents = paths(&["notepad", "paint"]);
    let run = |query: &str, mode, hide_windows_tools| {
        let listing = Listing {
            query,
            mode,
            show_extras: false,
            recents: &recents,
            hide_windows_tools,
            hidden: &hidden,
        };
        build(&apps, &listing, 8, &FILTERS)
    };
    assert_eq!(run("", ListMode::All, false), [1, 2]);
    assert_eq!(run("", ListMode::All, true), [1]);
    assert_eq!(run("", ListMode::Recents, true), [2, 0]);
    assert_eq!(run("paint", ListMode::All, true), [0]);
    assert_eq!(run("notepad", ListMode::All, true), [2]);
}

#[test]
fn all_is_the_whole_list_a_to_z_ignoring_case() {
    assert_eq!(run("", ListMode::All, false, &[]), [2, 3, 0]);
    assert_eq!(run("", ListMode::All, true, &[]), [2, 3, 0, 1]);
}

#[test]
fn recents_keep_their_order_and_skip_missing_and_repeats() {
    let recents = paths(&["notepad", "gone", "Uninstall x", "notepad"]);
    assert_eq!(run("", ListMode::Recents, false, &recents), [3, 1]);
    assert!(run("", ListMode::Recents, false, &[]).is_empty());
}

#[test]
fn a_query_searches_extras_too_and_is_limited() {
    assert_eq!(run("unins", ListMode::Recents, false, &[]), [1]);
    assert_eq!(run("a", ListMode::All, false, &[]).len(), 2);
}

#[test]
fn icons_load_recents_first_then_the_rest_once_each() {
    let apps = apps(&["b", "c", "a"]);
    let order = load_order(&apps, &paths(&["c", "gone"]));
    assert_eq!(order, paths(&["c", "a", "b"]));
}
