//! Tells real apps apart from uninstallers, help links and the like.

use std::path::{Component, Path};

use crate::types::AppEntry;

/// Start Menu folders that Windows and its SDK fill with utilities.
const TOOL_FOLDERS: &[&str] = &[
    "accessibility",
    "administrative tools",
    "system tools",
    "windows accessibility",
    "windows administrative tools",
    "windows ease of access",
    "windows kits",
    "windows powershell",
    "windows system",
];

/// Built-in utilities that sit outside those folders on some machines.
const TOOLS: &[&str] = &[
    "administrative tools",
    "character map",
    "click to do",
    "get started",
    "internet explorer",
    "livecaptions",
    "magnify",
    "math input panel",
    "narrator",
    "on-screen keyboard",
    "quick assist",
    "remote desktop connection",
    "steps recorder",
    "voiceaccess",
    "windows backup",
    "windows fax and scan",
    "windows media player legacy",
    "windows speech recognition",
    "windows tools",
    "xps viewer",
];

/// Everyday apps that stay listed even inside a tool folder.
const EVERYDAY: &[&str] = &[
    "calculator",
    "file explorer",
    "notepad",
    "paint",
    "snipping tool",
];

/// Whether the shortcut is a built-in Windows utility.
pub fn is_windows_tool(app: &AppEntry) -> bool {
    let name = app.name.to_lowercase();
    let name = name.as_str();
    !EVERYDAY.contains(&name) && (TOOLS.contains(&name) || in_tool_folder(&app.path))
}

/// Looks only at the top folder below `Start Menu\Programs`, or the one
/// inside `Accessories`, so vendor and user folder names never match.
fn in_tool_folder(path: &Path) -> bool {
    let Some(folder) = path.parent() else {
        return false;
    };
    let parts: Vec<String> = folder
        .components()
        .filter_map(|part| match part {
            Component::Normal(part) => Some(part.to_string_lossy().to_lowercase()),
            _ => None,
        })
        .collect();
    let mut below = parts
        .iter()
        .map(String::as_str)
        .skip_while(|part| *part != "start menu")
        .skip(1)
        .skip_while(|part| *part != "programs")
        .skip(1);
    let top = match below.next() {
        Some("accessories") => below.next(),
        top => top,
    };
    top.is_some_and(|folder| TOOL_FOLDERS.contains(&folder))
}

/// Endings that mark a shortcut as documentation or a web link.
const ENDINGS: &[&[&str]] = &[
    &["help"],
    &["documentation"],
    &["module", "docs"],
    &["help", "guide"],
    &["manual"],
    &["manuals"],
    &["user", "guide"],
    &["user's", "guide"],
    &["faq"],
    &["faqs"],
    &["changelog"],
    &["release", "notes"],
    &["website"],
    &["web", "site"],
    &["on", "the", "web"],
    &["homepage"],
    &["home", "page"],
    &["read", "me"],
];

/// Real apps whose names look like one of the endings.
const APPS: &[&[&str]] = &[&["get", "help"]];

/// Whether the shortcut called `name` is something other than an app.
pub fn is_extra(name: &str) -> bool {
    let name = without_notes(name).to_lowercase();
    let words: Vec<&str> = name
        .split(|c: char| !c.is_alphanumeric() && c != '\'')
        .filter(|word| !word.is_empty())
        .collect();
    if APPS.contains(&words.as_slice()) {
        return false;
    }
    // "Uninstall Foo" and "Foo Uninstall", but not a "Foo Uninstaller" product.
    words.first() == Some(&"uninstall")
        || words.last() == Some(&"uninstall")
        || words.contains(&"readme")
        || words.starts_with(&["documentation", "for"])
        || ENDINGS.iter().any(|ending| words.ends_with(ending))
}

/// Drops trailing notes such as "(64-bit)".
fn without_notes(name: &str) -> &str {
    let mut name = name.trim_end();
    while let Some((head, _)) = name
        .strip_suffix(')')
        .and_then(|inner| inner.rsplit_once('('))
    {
        name = head.trim_end();
    }
    name
}

#[cfg(test)]
mod tests;
