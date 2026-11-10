use super::*;

#[test]
fn defaults_are_valid_and_keychain_is_off() {
    let settings = DesktopSettings::default();

    assert_eq!(validate(&settings), Ok(()));
    assert!(!settings.keychain_tokens);
    assert!(!settings.local_server.allowed);
}

#[test]
fn an_older_file_gets_quit_and_spelling_defaults() {
    let loaded: DesktopSettings =
        serde_json::from_str(r#"{"global_shortcut": "Alt+K"}"#).expect("older file parses");

    assert!(loaded.confirm_quit && loaded.spellcheck);
}

#[test]
fn missing_file_writes_defaults_and_round_trips() {
    let dir = std::env::temp_dir().join(format!("markhor-desktop-{}", std::process::id()));
    let path = dir.join(SETTINGS_FILE);
    let _ = fs::remove_file(&path);

    assert_eq!(load(&path), Ok(DesktopSettings::default()));
    assert_eq!(load(&path), Ok(DesktopSettings::default()));
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn rejects_bad_server_urls_and_unknown_keys() {
    let mut settings = DesktopSettings::default();
    settings.servers[0].url = "ftp://example.com".to_owned();

    assert!(validate(&settings).is_err());
    assert!(serde_json::from_str::<DesktopSettings>(r#"{"tokens": []}"#).is_err());
}
