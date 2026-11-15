use std::os::unix::fs::symlink;

use super::*;

fn load(root: &Path, paths: &[&str], cap: usize) -> Vec<Entry> {
    let paths: Vec<String> = paths.iter().map(|path| (*path).to_owned()).collect();

    load_all(root, &paths, None, &Budget::new(cap)).unwrap()
}

fn names(entries: &[Entry]) -> Vec<&str> {
    entries.iter().map(|entry| &*entry.path).collect()
}

#[test]
fn binary_oversized_missing_and_linked_files_are_left_out() {
    let dir = crate::files::real_tempdir::real_tempdir();
    let outside = crate::files::real_tempdir::real_tempdir();
    let root = dir.path();

    std::fs::write(root.join("ok.txt"), "text\n").unwrap();
    std::fs::write(root.join("blob.bin"), b"a\0b").unwrap();
    std::fs::write(root.join("big.txt"), vec![b'x'; 4 * 1024 * 1024 + 1]).unwrap();
    std::fs::write(outside.path().join("secret.txt"), "secret\n").unwrap();
    symlink(outside.path().join("secret.txt"), root.join("link.txt")).unwrap();

    let entries = load(
        root,
        &["ok.txt", "blob.bin", "big.txt", "gone.txt", "link.txt"],
        1 << 20,
    );

    assert_eq!(names(&entries), ["ok.txt"]);
}

#[test]
fn a_file_under_a_symlinked_folder_that_leaves_the_root_is_not_read() {
    let dir = crate::files::real_tempdir::real_tempdir();
    let outside = crate::files::real_tempdir::real_tempdir();
    let root = dir.path();

    std::fs::write(outside.path().join("secret.txt"), "secret\n").unwrap();
    symlink(outside.path(), root.join("swapped")).unwrap();
    std::fs::create_dir(root.join("real")).unwrap();
    std::fs::write(root.join("real/in.txt"), "in\n").unwrap();

    let entries = load(root, &["swapped/secret.txt", "real/in.txt"], 1 << 20);

    assert_eq!(names(&entries), ["real/in.txt"]);
}

#[test]
fn text_over_the_budget_stays_on_disk_but_the_file_is_still_listed() {
    let dir = crate::files::real_tempdir::real_tempdir();

    std::fs::write(dir.path().join("a.txt"), "12345").unwrap();
    std::fs::write(dir.path().join("b.txt"), "67890").unwrap();

    let entries = load(dir.path(), &["a.txt", "b.txt"], 7);

    assert_eq!(names(&entries), ["a.txt", "b.txt"]);
    assert_eq!(entries.iter().filter(|e| e.text.is_some()).count(), 1);
}

#[test]
fn a_file_that_cannot_fit_the_budget_is_not_read_at_all() {
    use std::os::unix::fs::PermissionsExt;

    let dir = crate::files::real_tempdir::real_tempdir();
    let big = dir.path().join("big.txt");

    std::fs::write(dir.path().join("a.txt"), "12345").unwrap();
    std::fs::write(&big, "x".repeat(100)).unwrap();
    std::fs::set_permissions(&big, std::fs::Permissions::from_mode(0o000)).unwrap();

    let entries = load(dir.path(), &["a.txt", "big.txt"], 10);

    assert_eq!(names(&entries), ["a.txt", "big.txt"]);
    assert!(entries[1].text.is_none());
}

#[test]
fn an_unchanged_file_is_reused_and_a_changed_one_is_read_again() {
    let dir = crate::files::real_tempdir::real_tempdir();

    std::fs::write(dir.path().join("same.txt"), "one\n").unwrap();
    std::fs::write(dir.path().join("edit.txt"), "one\n").unwrap();

    let first = load(dir.path(), &["same.txt", "edit.txt"], 1 << 20);
    let index = Index::new(first, std::time::Duration::ZERO);

    std::fs::write(dir.path().join("edit.txt"), "two!\n").unwrap();

    let paths = vec!["same.txt".to_owned(), "edit.txt".to_owned()];
    let next = load_all(dir.path(), &paths, Some(&index), &Budget::new(1 << 20)).unwrap();

    let same = |entry: &Entry| entry.text.clone().unwrap();

    assert!(Arc::ptr_eq(&same(&next[0]), &same(&index.entries[0])));
    assert_eq!(&*same(&next[1]), b"two!\n");
}

#[test]
fn a_folder_swapped_for_an_outside_link_after_a_read_is_never_followed() {
    let dir = crate::files::real_tempdir::real_tempdir();
    let outside = crate::files::real_tempdir::real_tempdir();
    let root = dir.path();

    std::fs::create_dir(root.join("real")).unwrap();
    std::fs::write(root.join("real/a.txt"), "in\n").unwrap();
    std::fs::write(root.join("real/b.txt"), "in\n").unwrap();
    std::fs::write(outside.path().join("b.txt"), "secret\n").unwrap();

    let mut safe = Safe::open(root).unwrap();

    assert!(read_rel(&mut safe, "real/a.txt").is_some());

    std::fs::rename(root.join("real"), root.join("moved")).unwrap();
    symlink(outside.path(), root.join("real")).unwrap();

    assert_ne!(
        read_rel(&mut safe, "real/b.txt").as_deref(),
        Some(&b"secret\n"[..])
    );
}

#[test]
fn a_missing_folder_is_an_error_not_an_empty_index() {
    let dir = crate::files::real_tempdir::real_tempdir();
    let gone = dir.path().join("gone");

    assert!(matches!(
        load_all(&gone, &["a".to_owned()], None, &Budget::new(10)),
        Err(LoadFailed::RootGone)
    ));
}

#[test]
fn a_root_swapped_for_an_outside_link_is_never_read() {
    let holder = crate::files::real_tempdir::real_tempdir();
    let outside = crate::files::real_tempdir::real_tempdir();
    let root = holder.path().join("chat");

    std::fs::write(outside.path().join("a"), "secret\n").unwrap();
    std::os::unix::fs::symlink(outside.path(), &root).unwrap();

    assert!(matches!(
        load_all(&root, &["a".to_owned()], None, &Budget::new(10)),
        Err(LoadFailed::RootGone)
    ));
}

#[test]
fn a_load_past_its_deadline_is_an_error_not_a_partial_index() {
    let dir = crate::files::real_tempdir::real_tempdir();

    std::fs::write(dir.path().join("a.txt"), "one\n").unwrap();

    let late = Budget::with_deadline(1 << 20, std::time::Instant::now());

    assert!(matches!(
        load_all(dir.path(), &["a.txt".to_owned()], None, &late),
        Err(LoadFailed::TimedOut)
    ));
}
