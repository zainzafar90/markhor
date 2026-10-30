use super::*;

#[test]
fn nothing_is_installed_until_the_marker_and_the_entry_both_exist() {
    let root = tempfile::tempdir().unwrap();
    let dir = current_dir(root.path());

    assert_eq!(installed_version(root.path(), "agy"), None);

    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("agy"), "bin").unwrap();

    assert_eq!(installed_version(root.path(), "agy"), None);

    std::fs::write(marker_path(&dir), marker_text("1.4.5", "ab")).unwrap();

    assert_eq!(
        installed_version(root.path(), "agy").as_deref(),
        Some("1.4.5")
    );
    assert_eq!(installed_entry(root.path(), "agy"), Some(dir.join("agy")));
    assert_eq!(installed_version(root.path(), "other"), None);
}

#[test]
fn the_agent_root_lives_under_the_data_folder() {
    let root = agent_root(Path::new("/data"));

    assert_eq!(root, Path::new("/data/agents/antigravity"));
    assert!(empty_folder(&root).starts_with(&root));
}
