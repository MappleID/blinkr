use super::*;

struct TempTree(PathBuf);

impl TempTree {
    fn new(label: &str) -> Self {
        let name = format!("launcher-scan-{label}-{}", std::process::id());
        let root = env::temp_dir().join(name);
        fs::create_dir_all(&root).unwrap();
        Self(root)
    }

    fn file(&self, relative: &str) {
        let path = self.0.join(relative);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, b"").unwrap();
    }
}

impl Drop for TempTree {
    fn drop(&mut self) {
        if let Err(error) = fs::remove_dir_all(&self.0) {
            eprintln!("cannot remove {}: {error}", self.0.display());
        }
    }
}

fn names(apps: &[AppEntry]) -> Vec<&str> {
    apps.iter().map(|app| app.name.as_str()).collect()
}

#[test]
fn finds_nested_shortcuts_sorted_by_name() {
    let tree = TempTree::new("nested");
    tree.file("zeta.lnk");
    tree.file("Tools/Deep/alpha.LNK");
    tree.file("Tools/Beta.Lnk");
    tree.file("Tools/readme.txt");
    tree.file("lnk");
    fs::create_dir_all(tree.0.join("folder.lnk")).unwrap();

    let apps = scan_roots(std::slice::from_ref(&tree.0)).unwrap();

    assert_eq!(names(&apps), ["alpha", "Beta", "zeta"]);
    assert_eq!(
        apps[0].path,
        tree.0.join("Tools").join("Deep").join("alpha.LNK")
    );
}

#[test]
fn removes_duplicate_names_across_roots() {
    let tree = TempTree::new("duplicates");
    tree.file("a/Notepad.lnk");
    tree.file("b/notepad.lnk");

    let apps = scan_roots(&[tree.0.join("b"), tree.0.join("a")]).unwrap();

    assert_eq!(apps.len(), 1);
    assert_eq!(apps[0].path, tree.0.join("a").join("Notepad.lnk"));
}

#[test]
fn tolerates_one_unreadable_root() {
    let tree = TempTree::new("one-root");
    tree.file("app.lnk");

    let apps = scan_roots(&[tree.0.join("missing"), tree.0.clone()]).unwrap();

    assert_eq!(names(&apps), ["app"]);
}

#[test]
fn fails_when_no_root_is_readable() {
    let tree = TempTree::new("no-root");

    let result = scan_roots(&[tree.0.join("missing"), tree.0.join("gone")]);

    assert!(matches!(result, Err(AppError::NoStartMenu)));
    assert!(matches!(scan_roots(&[]), Err(AppError::NoStartMenu)));
}

#[test]
fn keeps_game_url_files_and_drops_web_links() {
    let tree = TempTree::new("urls");
    tree.file("Game.url");
    tree.file("Site.url");
    let link = |url: &str| format!("[InternetShortcut]\nURL={url}\n");
    fs::write(tree.0.join("Game.url"), link("steam://rungameid/440")).unwrap();
    fs::write(tree.0.join("Site.url"), link("https://example.com")).unwrap();

    let apps = scan_roots(std::slice::from_ref(&tree.0)).unwrap();

    assert_eq!(names(&apps), ["Game"]);
}

#[test]
fn shortcuts_win_over_games_and_store_apps() {
    let entry = |name: &str, path: &str| AppEntry {
        name: name.to_owned(),
        path: PathBuf::from(path),
    };
    let apps = merge(vec![
        entry("app", r"shell:AppsFolder\Family!App"),
        entry("App", r"C:\z\App.lnk"),
        entry("Game", r"shell:AppsFolder\Family!Game"),
        entry("game", r"C:\z\game.url"),
    ]);

    let paths: Vec<_> = apps.iter().map(|app| app.path.as_path()).collect();
    assert_eq!(
        paths,
        [Path::new(r"C:\z\App.lnk"), Path::new(r"C:\z\game.url")]
    );
}
