use super::*;

fn url_file(url: &str) -> String {
    format!("[InternetShortcut]\r\nIconIndex=0\r\nURL={url}\r\n")
}

#[test]
fn accepts_game_client_links() {
    for url in [
        "steam://rungameid/440",
        "STEAM://RunGameId/440",
        "com.epicgames.launcher://apps/Fortnite?action=launch&silent=true",
        "uplay://launch/635/0",
        "battlenet://WoW",
        "origin2://game/launch?offerIds=1",
    ] {
        assert!(starts_a_game(&url_file(url)), "{url}");
    }
}

#[test]
fn rejects_web_links_and_other_files() {
    for contents in [
        url_file("https://store.steampowered.com/app/440"),
        url_file("steam://store/440"),
        url_file("file:///C:/notes.txt"),
        url_file(""),
        "[Other]\r\nURL=steam://rungameid/440\r\n".to_owned(),
        "URL=steam://rungameid/440".to_owned(),
        String::new(),
    ] {
        assert!(!starts_a_game(&contents), "{contents}");
    }
}

#[test]
fn decodes_byte_order_marks() {
    let text = url_file("steam://rungameid/440");
    let mut wide = vec![0xFF, 0xFE];
    wide.extend(text.encode_utf16().flat_map(u16::to_le_bytes));
    let mut marked = vec![0xEF, 0xBB, 0xBF];
    marked.extend_from_slice(text.as_bytes());

    for bytes in [wide, marked, text.clone().into_bytes()] {
        assert_eq!(decode(&bytes), text);
    }
}
