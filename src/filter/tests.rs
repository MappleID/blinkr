use std::path::PathBuf;

use super::{is_extra, is_windows_tool};
use crate::types::AppEntry;

/// An entry for the shortcut at `relative` below the Start Menu.
fn entry(relative: &str) -> AppEntry {
    let path =
        PathBuf::from(r"C:\ProgramData\Microsoft\Windows\Start Menu\Programs").join(relative);
    let name = path.file_stem().unwrap().to_string_lossy().into_owned();
    AppEntry { name, path }
}

#[test]
fn hides_built_in_utilities() {
    for path in [
        r"Administrative Tools\services.lnk",
        r"Windows Administrative Tools\Event Viewer.lnk",
        r"System Tools\Task Manager.lnk",
        r"Accessories\System Tools\Character Map.lnk",
        r"Windows System\Run.lnk",
        r"Windows PowerShell\Windows PowerShell ISE 5.1.lnk",
        r"Windows Kits\Windows App Certification Kit\Windows App Cert Kit.lnk",
        r"Accessibility\VoiceAccess.lnk",
        r"Windows Ease of Access\Magnify.lnk",
        r"Accessories\Remote Desktop Connection.lnk",
        r"Accessories\Steps Recorder.lnk",
        "Administrative Tools.lnk",
    ] {
        assert!(is_windows_tool(&entry(path)), "{path}");
    }
}

#[test]
fn keeps_everyday_and_third_party_apps() {
    for path in [
        "Adobe Acrobat.lnk",
        "File Explorer.lnk",
        r"System Tools\File Explorer.lnk",
        r"Accessories\Paint.lnk",
        r"Accessories\Snipping Tool.lnk",
        r"Accessories\Notepad.lnk",
        r"Git\Git Bash.lnk",
        r"Vendor\System Tools\Vendor Cleaner.lnk",
        "WSL.lnk",
    ] {
        assert!(!is_windows_tool(&entry(path)), "{path}");
    }
}

#[test]
fn folders_above_the_start_menu_do_not_count() {
    for path in [
        r"C:\Users\System Tools\AppData\Roaming\Microsoft\Windows\Start Menu\Programs\App.lnk",
        r"C:\System Tools\App.lnk",
        "App.lnk",
    ] {
        let app = AppEntry {
            name: "App".to_owned(),
            path: PathBuf::from(path),
        };
        assert!(!is_windows_tool(&app), "{path}");
    }
}

#[test]
fn hides_uninstallers_and_documentation() {
    for name in [
        "Uninstall Foo",
        "UNINSTALL",
        "Foo - Uninstall",
        "Uninstall Foo (x64)",
        "7-Zip Help",
        "Ryzen Master Help Guide",
        "Documentation for UWP Apps",
        "Website",
        "Help",
        "Node.js documentation",
        "Node.js website",
        "Python 3.13 Manuals (64-bit)",
        "Python 3.13 Module Docs (64-bit)",
        "Git Release Notes",
        "Git FAQs (Frequently Asked Questions)",
        "Console RAR manual",
        "ReadMe First",
        "Read Me",
        "Foo User's Guide",
    ] {
        assert!(is_extra(name), "{name}");
    }
}

#[test]
fn keeps_real_apps() {
    for name in [
        "Get Help",
        "HelpNDoc",
        "Revo Uninstaller",
        "Revo Uninstaller Pro",
        "IObit Uninstaller (64-bit)",
        "Website Watcher",
        "WebSite X5",
        "Manual Camera",
        "Help Scout",
        "Docker Desktop",
        "Google Docs",
        "Reinstall Manager",
        "",
        "()",
    ] {
        assert!(!is_extra(name), "{name}");
    }
}

#[test]
fn judges_store_apps_and_games_by_name_only() {
    let app = |name: &str, path: &str| AppEntry {
        name: name.to_owned(),
        path: PathBuf::from(path),
    };
    for name in ["Quick Assist", "Click to Do", "Windows Backup"] {
        let entry = app(name, r"shell:AppsFolder\Family!App");
        assert!(is_windows_tool(&entry), "{name}");
    }
    for name in ["Calculator", "Get Help", "Windows Security", "Spotify"] {
        let entry = app(name, r"shell:AppsFolder\Family!App");
        assert!(!is_windows_tool(&entry) && !is_extra(name), "{name}");
    }
    let game = app("Terraria", r"C:\Users\Me\Desktop\Terraria.url");
    assert!(!is_windows_tool(&game) && !is_extra(&game.name));
}
