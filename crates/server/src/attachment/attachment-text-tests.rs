use super::*;

fn file_with(bytes: &[u8]) -> (tempfile::TempDir, std::path::PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("f");

    std::fs::write(&path, bytes).unwrap();

    (dir, path)
}

#[test]
fn text_like_follows_mime_then_extension() {
    assert!(is_text_like("a.bin", "text/plain; charset=utf-8"));
    assert!(is_text_like("a.json", "application/octet-stream"));
    assert!(is_text_like("NOTES.MD", "application/octet-stream"));
    assert!(is_text_like("a", "application/json"));
    assert!(!is_text_like("a.pdf", "application/pdf"));
    assert!(!is_text_like("a.docx", "application/octet-stream"));
}

#[test]
fn a_utf8_file_within_the_limit_reads_whole() {
    let (_dir, path) = file_with("héllo\nworld".as_bytes());

    assert_eq!(read_text(&path, 64).unwrap(), "héllo\nworld");
}

#[test]
fn a_file_over_the_limit_is_refused_without_a_partial_read() {
    let (_dir, path) = file_with(&[b'a'; 65]);

    assert_eq!(
        read_text(&path, 64).unwrap_err(),
        TextError::TooLarge { limit: 64 }
    );
    assert!(read_text(&path, 65).is_ok());
}

#[test]
fn binary_and_invalid_utf8_are_refused() {
    let (_a, invalid) = file_with(&[0xff, 0xfe, 0x41]);
    let (_b, nul) = file_with(b"ab\0cd");

    assert_eq!(read_text(&invalid, 64).unwrap_err(), TextError::NotText);
    assert_eq!(read_text(&nul, 64).unwrap_err(), TextError::NotText);
}

#[test]
fn a_missing_file_is_unreadable_not_empty() {
    let error = read_text(Path::new("/no/such/markhor-file"), 64).unwrap_err();

    assert!(matches!(error, TextError::Unreadable(_)));
}

#[test]
fn notes_name_the_file_and_the_reason() {
    assert_eq!(
        inline_note("a.csv", "x,y"),
        "[Attached file \"a.csv\":]\n--- begin a.csv ---\nx,y\n--- end a.csv ---"
    );
    assert_eq!(
        refused_note(
            "a.csv",
            Path::new("/d/1"),
            &TextError::TooLarge { limit: 262_144 }
        ),
        "[Attached file \"a.csv\" is saved at: /d/1 (text not inlined: larger than 256 KiB)]"
    );
}
