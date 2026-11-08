use std::os::unix::fs::PermissionsExt;

use super::*;

#[test]
fn the_default_folder_follows_the_variable_then_the_home_folder() {
    let home = || Some(OsString::from("/h"));

    assert_eq!(
        default_folder(Harness::Claude, Some("/c".into()), home()),
        Some(PathBuf::from("/c"))
    );
    assert_eq!(
        default_folder(Harness::Claude, Some("".into()), home()),
        Some(PathBuf::from("/h/.claude"))
    );
    assert_eq!(
        default_folder(Harness::Codex, Some("~/.codex-x".into()), home()),
        Some(PathBuf::from("/h/.codex-x"))
    );
    assert_eq!(
        default_folder(Harness::Codex, None, home()),
        Some(PathBuf::from("/h/.codex"))
    );
    assert_eq!(
        default_folder(Harness::Pi, None, home()),
        Some(PathBuf::from("/h/.pi/agent"))
    );
    assert_eq!(default_folder(Harness::Claude, None, None), None);
    assert_eq!(default_folder(Harness::Fake, None, home()), None);
}

#[test]
fn an_owned_folder_is_made_empty_with_owner_only_access() {
    let data = tempfile::tempdir().unwrap();
    let id = AccountId::new_v7();
    let folder = owned_folder(data.path(), Harness::Claude, id);

    create_owned(&folder).unwrap();

    let mode = |path: &Path| std::fs::metadata(path).unwrap().permissions().mode() & 0o777;

    assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 0);
    assert_eq!(mode(&folder), 0o700);
    assert_eq!(mode(&data.path().join(ACCOUNTS_DIR)), 0o700);
    assert!(folder.ends_with(format!("accounts/claude/{id}")));
}

#[test]
fn the_live_default_folder_is_refused_for_an_existing_folder_account() {
    let (_keep, live) = real_base();
    let text = live.display().to_string();
    let refused = check_existing(&text, Harness::Claude, Some(&live));

    assert!(
        refused
            .unwrap_err()
            .to_string()
            .contains("own login folder")
    );
}

#[test]
fn a_symlink_to_the_default_folder_is_refused_too() {
    let (_keep, live) = real_base();
    let (_links_keep, links) = real_base();
    let link = links.join("alias");

    std::os::unix::fs::symlink(&live, &link).unwrap();

    let refused = check_existing(&link.display().to_string(), Harness::Codex, Some(&live));

    assert!(refused.is_err());
}

#[test]
fn a_relative_missing_or_file_path_is_refused_and_a_real_folder_is_kept() {
    let (_keep, dir) = real_base();
    let file = dir.join("f");

    std::fs::write(&file, "").unwrap();

    assert!(check_existing("relative/path", Harness::Pi, None).is_err());
    assert!(check_existing("/no/such/folder/here", Harness::Pi, None).is_err());
    assert!(check_existing(&file.display().to_string(), Harness::Pi, None).is_err());
    assert!(check_existing("/tmp\n/x", Harness::Pi, None).is_err());
    assert_eq!(
        check_existing(&dir.display().to_string(), Harness::Pi, None).unwrap(),
        dir
    );
}

#[test]
fn a_folder_without_a_row_is_found_and_a_known_one_is_not() {
    let data = tempfile::tempdir().unwrap();
    let known = AccountId::new_v7();
    let orphan = AccountId::new_v7();

    create_owned(&owned_folder(data.path(), Harness::Claude, known)).unwrap();
    create_owned(&owned_folder(data.path(), Harness::Pi, orphan)).unwrap();
    create_owned(
        &data
            .path()
            .join(ACCOUNTS_DIR)
            .join("claude")
            .join("not-an-id"),
    )
    .unwrap();

    let found = found_folders(data.path(), &[known]).unwrap();

    assert_eq!(found.len(), 1);
    assert_eq!(found[0].harness, Harness::Pi);
    assert!(found[0].folder.ends_with(&orphan.to_string()));
}

#[test]
fn no_accounts_folder_means_nothing_found() {
    let data = tempfile::tempdir().unwrap();

    assert!(found_folders(data.path(), &[]).unwrap().is_empty());
}

#[test]
fn a_folder_the_server_cannot_read_is_refused() {
    let (_keep, dir) = real_base();
    let text = dir.display().to_string();

    std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o000)).unwrap();

    let refused = check_existing(&text, Harness::Pi, None);

    std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700)).unwrap();

    assert!(refused.unwrap_err().to_string().contains("cannot read"));
}

fn real_base() -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let base = std::fs::canonicalize(dir.path()).unwrap();

    (dir, base)
}

#[test]
fn a_symlinked_folder_or_parent_is_refused_without_following_it() {
    let (_keep, base) = real_base();
    let real = base.join("real");
    let link = base.join("link");

    std::fs::create_dir_all(real.join("inner")).unwrap();
    std::os::unix::fs::symlink(&real, &link).unwrap();

    for text in [link.clone(), link.join("inner")] {
        let refused = check_existing(&text.display().to_string(), Harness::Pi, None);

        assert!(refused.unwrap_err().to_string().contains("symlink"));
    }

    assert!(check_existing(&real.join("inner").display().to_string(), Harness::Pi, None).is_ok());
}

#[test]
fn a_path_with_dot_dot_is_refused() {
    let (_keep, base) = real_base();
    let real = base.join("real");

    std::fs::create_dir(&real).unwrap();

    let sneaky = format!("{}/../real", real.display());

    assert!(check_existing(&sneaky, Harness::Pi, None).is_err());
}
