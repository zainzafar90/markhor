use super::*;

#[test]
fn escapes_absolute_and_empty_paths_are_refused() {
    for text in ["", "/etc/passwd", "../x", "a/../../b", "a\0b"] {
        assert!(relative_file(text).is_err(), "{text:?}");
    }

    assert_eq!(
        relative_file("./src/.env").unwrap(),
        PathBuf::from("src/.env")
    );
}

#[test]
fn text_is_read_but_binaries_and_symlink_escapes_are_refused() {
    let outside = tempfile::tempdir().unwrap();
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();

    std::fs::write(root.join("a.txt"), "hi\n").unwrap();
    std::fs::write(root.join("b.bin"), [0u8, 1, 2]).unwrap();
    std::fs::write(outside.path().join("secret"), "no").unwrap();
    std::os::unix::fs::symlink(outside.path().join("secret"), root.join("link")).unwrap();

    let read = read_file(root, Pin::Trusted, Path::new("a.txt")).unwrap();

    assert_eq!(
        (read.text.as_str(), read.size, read.truncated),
        ("hi\n", 3, false)
    );
    assert_eq!(
        read_file(root, Pin::Trusted, Path::new("b.bin"))
            .unwrap_err()
            .code(),
        ErrorCode::Unsupported
    );
    assert_eq!(
        read_file(root, Pin::Trusted, Path::new("link"))
            .unwrap_err()
            .code(),
        ErrorCode::PathOutsideHome
    );
}

#[test]
fn a_large_file_is_cut_at_the_cap_and_marked_truncated() {
    let dir = tempfile::tempdir().unwrap();
    let size = usize::try_from(MAX_READ_BYTES).unwrap() + 10;

    std::fs::write(dir.path().join("big.txt"), "a".repeat(size)).unwrap();

    let read = read_file(dir.path(), Pin::Trusted, Path::new("big.txt")).unwrap();

    assert_eq!(read.text.len() as u64, MAX_READ_BYTES);
    assert!(read.truncated);
}
