use super::*;

#[test]
fn defaults_are_valid_and_carry_no_keychain_switch() {
    let settings = DesktopSettings::default();
    let text = serde_json::to_string(&settings).expect("encodes");

    assert_eq!(validate(&settings), Ok(()));
    assert!(!text.contains("keychain_tokens"));
    assert!(!settings.local_server.allowed);
}

#[test]
fn an_old_keychain_switch_still_loads_and_is_dropped_on_save() {
    let loaded: DesktopSettings =
        serde_json::from_str(r#"{"keychain_tokens": false}"#).expect("older file parses");
    let text = serde_json::to_string(&loaded).expect("encodes");

    assert!(!text.contains("keychain_tokens"));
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

#[test]
fn an_old_updater_block_loads_and_is_dropped_on_save() {
    let old = r#"{"updater": {"endpoint": "https://evil.test/u", "pubkey": "k"}}"#;
    let loaded: DesktopSettings = serde_json::from_str(old).expect("older file parses");
    let text = serde_json::to_string(&loaded).expect("encodes");

    assert!(!text.contains("updater") && !text.contains("evil.test"));
}
