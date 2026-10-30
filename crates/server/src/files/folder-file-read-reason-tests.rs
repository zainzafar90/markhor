use std::path::Path;

use markhor_contract::folder_files::{LineEnding, ReadOnlyReason};

use crate::files::open::Pin;
use crate::files::read::{MAX_READ_BYTES, read_file};

fn reason_of(dir: &Path, name: &str) -> Option<ReadOnlyReason> {
    read_file(dir, Pin::Trusted, Path::new(name))
        .unwrap()
        .reason
}

#[test]
fn a_plain_utf8_file_is_editable_and_vouched_for_by_its_hash() {
    let dir = tempfile::tempdir().unwrap();

    std::fs::write(dir.path().join("a.txt"), "hi\n").unwrap();

    let read = read_file(dir.path(), Pin::Trusted, Path::new("a.txt")).unwrap();

    assert_eq!(read.reason, None);
    assert_eq!(read.exact.unwrap().hash.len(), 64);
}

#[test]
fn a_bom_and_crlf_file_reads_as_plain_text_with_its_facts() {
    let dir = tempfile::tempdir().unwrap();

    std::fs::write(dir.path().join("a.txt"), b"\xEF\xBB\xBFa\r\nb\r\n").unwrap();

    let read = read_file(dir.path(), Pin::Trusted, Path::new("a.txt")).unwrap();
    let exact = read.exact.unwrap();

    assert_eq!(read.text, "a\nb\n");
    assert!(exact.bom);
    assert_eq!(exact.line_ending, LineEnding::Crlf);
}

#[test]
fn mixed_endings_bad_utf8_and_big_files_open_read_only_with_the_reason() {
    let dir = tempfile::tempdir().unwrap();
    let big = usize::try_from(MAX_READ_BYTES).unwrap() + 1;

    std::fs::write(dir.path().join("mixed"), b"a\r\nb\n").unwrap();
    std::fs::write(dir.path().join("bad"), b"a\xff\n").unwrap();
    std::fs::write(dir.path().join("big"), vec![b'a'; big]).unwrap();

    assert_eq!(
        reason_of(dir.path(), "mixed"),
        Some(ReadOnlyReason::MixedLineEndings)
    );
    assert_eq!(
        reason_of(dir.path(), "bad"),
        Some(ReadOnlyReason::InvalidUtf8)
    );
    assert_eq!(reason_of(dir.path(), "big"), Some(ReadOnlyReason::TooLarge));
    assert!(
        read_file(dir.path(), Pin::Trusted, Path::new("big"))
            .unwrap()
            .exact
            .is_none()
    );
}

#[test]
fn a_linked_or_hard_linked_or_dot_git_file_opens_read_only() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();

    std::fs::create_dir(root.join(".git")).unwrap();
    std::fs::write(root.join(".git/config"), "x").unwrap();
    std::fs::write(root.join("a.txt"), "x").unwrap();
    std::fs::hard_link(root.join("a.txt"), root.join("hard.txt")).unwrap();
    std::os::unix::fs::symlink("a.txt", root.join("soft.txt")).unwrap();

    assert_eq!(
        reason_of(root, ".git/config"),
        Some(ReadOnlyReason::GitFolder)
    );
    assert_eq!(reason_of(root, "hard.txt"), Some(ReadOnlyReason::HardLink));
    assert_eq!(reason_of(root, "soft.txt"), Some(ReadOnlyReason::Symlink));
}
