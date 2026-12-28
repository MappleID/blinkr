use super::*;

fn temp_dir(name: &str) -> PathBuf {
    let dir = env::temp_dir().join(format!("launcher-settings-{name}-{}", process::id()));
    if dir.exists() {
        fs::remove_dir_all(&dir).unwrap();
    }
    dir
}

const FONTS: [FontChoice; 7] = [
    FontChoice::Standard,
    FontChoice::Monospace,
    FontChoice::SegoeUi,
    FontChoice::ShareTechMono,
    FontChoice::Vt323,
    FontChoice::Audiowide,
    FontChoice::BubblegumSans,
];

const THEMES: [Theme; 7] = [
    Theme::Matrix,
    Theme::Amber,
    Theme::Ice,
    Theme::Graphite,
    Theme::Synthwave,
    Theme::Sunset,
    Theme::Ocean,
];

#[test]
fn save_creates_folder_and_round_trips_every_font_and_theme() {
    let dir = temp_dir("round-trip");
    let path = dir.join("nested").join(FILE_NAME);
    for (font, theme) in FONTS.into_iter().zip(THEMES) {
        let settings = Settings {
            font,
            font_size: 18,
            theme,
            ..Settings::default()
        };
        save_to(&path, &settings).unwrap();
        assert_eq!(load_from(&path).unwrap(), settings);
    }
    assert_eq!(fs::read_dir(dir.join("nested")).unwrap().count(), 1);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn missing_file_is_default_but_unreadable_path_is_error() {
    let dir = temp_dir("errors");
    assert_eq!(
        load_from(&dir.join(FILE_NAME)).unwrap(),
        Settings::default()
    );
    fs::create_dir_all(&dir).unwrap();
    assert!(matches!(load_from(&dir), Err(AppError::Settings { .. })));
    assert!(save_to(&dir, &Settings::default()).is_err());
    assert!(
        !dir.with_extension(format!("{}.tmp", process::id()))
            .exists()
    );
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn bad_fields_fall_back_individually() {
    let settings = parse("\u{feff}junk\nfont=comic\nfont_size = 20\r\nother=1");
    assert_eq!(settings.font, FontChoice::ShareTechMono);
    assert_eq!(settings.font_size, 20);
    let settings = parse("font=monospace\nfont_size=big");
    assert_eq!(settings.font, FontChoice::Monospace);
    assert_eq!(settings.font_size, Settings::default().font_size);
}

#[test]
fn font_size_is_clamped() {
    assert_eq!(parse("font_size=-4").font_size, MIN_FONT_SIZE);
    assert_eq!(parse("font_size=900").font_size, MAX_FONT_SIZE);
}

#[test]
fn old_or_unknown_theme_loads_as_default() {
    let old = parse("font=segoe_ui\nfont_size=16\n");
    assert_eq!(old.font, FontChoice::SegoeUi);
    assert_eq!(old.theme, Theme::Matrix);
    assert_eq!(parse("theme=plaid").theme, Theme::Matrix);
    assert_eq!(parse("theme = ocean\r").theme, Theme::Ocean);
}

#[test]
fn list_mode_and_extras_round_trip_and_fall_back() {
    let dir = temp_dir("lists");
    let path = dir.join(FILE_NAME);
    for (list_mode, show_extras) in [(ListMode::All, true), (ListMode::Recents, false)] {
        let settings = Settings {
            list_mode,
            show_extras,
            hide_windows_tools: !show_extras,
            ..Settings::default()
        };
        save_to(&path, &settings).unwrap();
        assert_eq!(load_from(&path).unwrap(), settings);
    }
    fs::remove_dir_all(dir).unwrap();
    assert!(
        serialize(&Settings::default())
            .contains("list=all\nshow_extras=false\nhide_windows_tools=false\n")
    );
    assert!(parse("hide_windows_tools = true\r").hide_windows_tools);
    let bad = parse("list=grid\nshow_extras=yes\nhide_windows_tools=1");
    assert!(!bad.hide_windows_tools);
    assert_eq!(bad.list_mode, ListMode::All);
    assert!(!bad.show_extras);
}
