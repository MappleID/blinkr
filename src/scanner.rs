use std::{env, fs, path::Path, path::PathBuf};

use crate::types::{AppEntry, AppError};

const START_MENU: &str = r"Microsoft\Windows\Start Menu\Programs";

/// Indexes the `.lnk` files of the all-users and per-user Start Menus.
pub fn scan() -> Result<Vec<AppEntry>, AppError> {
    let roots: Vec<PathBuf> = ["ProgramData", "APPDATA"]
        .into_iter()
        .filter_map(|variable| {
            let base = env::var_os(variable);
            if base.is_none() {
                eprintln!("environment variable {variable} is not set");
            }
            base.map(|base| PathBuf::from(base).join(START_MENU))
        })
        .collect();
    scan_roots(&roots)
}

fn scan_roots(roots: &[PathBuf]) -> Result<Vec<AppEntry>, AppError> {
    let mut apps = Vec::new();
    let mut pending = Vec::new();
    let mut any_root_readable = false;

    for root in roots {
        any_root_readable |= read_folder(root, &mut pending, &mut apps);
    }
    if !any_root_readable {
        return Err(AppError::NoStartMenu);
    }
    while let Some(folder) = pending.pop() {
        read_folder(&folder, &mut pending, &mut apps);
    }

    // The path breaks ties, so the surviving duplicate does not depend on walk order.
    apps.sort_by_cached_key(|app| (app.name.to_lowercase(), app.path.clone()));
    apps.dedup_by_key(|app| app.name.to_lowercase());
    Ok(apps)
}

/// Collects one folder's subfolders and shortcuts; returns `false` if it cannot be opened.
fn read_folder(folder: &Path, pending: &mut Vec<PathBuf>, apps: &mut Vec<AppEntry>) -> bool {
    let entries = match fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(error) => {
            eprintln!("cannot read folder {}: {error}", folder.display());
            return false;
        }
    };
    for entry in entries {
        let entry = match entry {
            Ok(entry) => entry,
            Err(error) => {
                eprintln!("cannot read an entry in {}: {error}", folder.display());
                continue;
            }
        };
        let path = entry.path();
        // `file_type` does not follow links, so junctions cannot cause a cycle.
        match entry.file_type() {
            Ok(kind) if kind.is_dir() => pending.push(path),
            Ok(_) => apps.extend(shortcut(path)),
            Err(error) => eprintln!("cannot inspect {}: {error}", path.display()),
        }
    }
    true
}

fn shortcut(path: PathBuf) -> Option<AppEntry> {
    if !path.extension()?.eq_ignore_ascii_case("lnk") {
        return None;
    }
    let name = path.file_stem()?.to_string_lossy().into_owned();
    Some(AppEntry { name, path })
}

#[cfg(test)]
mod tests {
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
}
