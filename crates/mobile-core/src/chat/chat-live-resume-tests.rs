use std::path::Path;

use super::*;

fn key(path: &str, size: u64) -> ResumeKey {
    ResumeKey::of_file(Path::new(path), size, "a.bin", "application/octet-stream")
}

#[test]
fn the_same_file_gets_the_same_attachment_id_until_forgotten() {
    let mut resumes = Resumes::default();
    let first = resumes.id_for(&key("/x/a", 10));

    assert_eq!(resumes.id_for(&key("/x/a", 10)), first);
    assert_ne!(resumes.id_for(&key("/x/a", 11)), first);

    resumes.forget(&key("/x/a", 10));

    assert_ne!(resumes.id_for(&key("/x/a", 10)), first);
}

#[test]
fn a_rewritten_file_gets_a_new_attachment_id() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("f.bin");

    std::fs::write(&path, b"one").unwrap();

    let before = ResumeKey::of_file(&path, 3, "f.bin", "x/y");
    let mut resumes = Resumes::default();
    let first = resumes.id_for(&before);
    let file = std::fs::OpenOptions::new().write(true).open(&path).unwrap();

    file.set_modified(SystemTime::now() + std::time::Duration::from_secs(60))
        .unwrap();

    let after = ResumeKey::of_file(&path, 3, "f.bin", "x/y");

    assert_ne!(resumes.id_for(&after), first);
}

#[test]
fn only_the_newest_eight_uploads_are_held() {
    let mut resumes = Resumes::default();
    let first = resumes.id_for(&key("/x/0", 1));

    for index in 1..=8 {
        resumes.id_for(&key(&format!("/x/{index}"), 1));
    }

    assert_ne!(resumes.id_for(&key("/x/0", 1)), first);
    assert!(resumes.held.len() <= MAX_HELD);
}
