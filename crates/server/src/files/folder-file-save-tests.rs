use crate::files::real_tempdir::real_tempdir;
use std::os::unix::fs::PermissionsExt;

use super::*;

pub(super) fn put(root: &Path, name: &str, bytes: &[u8]) -> String {
    std::fs::write(root.join(name), bytes).unwrap();

    hash_hex(bytes)
}

pub(super) fn save(root: &Path, name: &str, text: &str, hash: &str) -> Result<Saved, OpError> {
    save_file(
        root,
        &Save {
            path: name,
            text,
            expected_hash: hash,
            overwrite: false,
        },
    )
}

pub(super) fn names(root: &Path) -> Vec<String> {
    let mut found: Vec<String> = std::fs::read_dir(root)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();

    found.sort();

    found
}

pub(super) fn code(result: Result<Saved, OpError>) -> ErrorCode {
    result.unwrap_err().code()
}

#[test]
fn a_matching_hash_saves_and_returns_the_hash_of_the_new_bytes() {
    let dir = real_tempdir();
    let hash = put(dir.path(), "a.txt", b"old\n");
    let saved = save(dir.path(), "a.txt", "new\n", &hash).unwrap();

    assert_eq!(std::fs::read(dir.path().join("a.txt")).unwrap(), b"new\n");
    assert_eq!(saved.hash, hash_hex(b"new\n"));
    assert_eq!(saved.size, 4);
    assert_eq!(names(dir.path()), ["a.txt"]);
}

#[test]
fn a_stale_hash_is_a_conflict_and_nothing_is_written() {
    let dir = real_tempdir();
    let opened = hash_hex(b"old\n");

    put(dir.path(), "a.txt", b"agent changed it\n");

    assert_eq!(
        code(save(dir.path(), "a.txt", "mine\n", &opened)),
        ErrorCode::FileConflict
    );
    assert_eq!(
        std::fs::read(dir.path().join("a.txt")).unwrap(),
        b"agent changed it\n"
    );
    assert_eq!(names(dir.path()), ["a.txt"]);
}

#[test]
fn a_confirmed_overwrite_replaces_a_changed_file() {
    let dir = real_tempdir();

    put(dir.path(), "a.txt", b"agent changed it\n");

    let request = Save {
        path: "a.txt",
        text: "mine\n",
        expected_hash: &hash_hex(b"old\n"),
        overwrite: true,
    };

    save_file(dir.path(), &request).unwrap();

    assert_eq!(std::fs::read(dir.path().join("a.txt")).unwrap(), b"mine\n");
}

#[test]
fn a_change_landing_between_the_check_and_the_rename_is_still_a_conflict() {
    let dir = real_tempdir();
    let hash = put(dir.path(), "a.txt", b"old\n");
    let file = dir.path().join("a.txt");
    let request = Save {
        path: "a.txt",
        text: "mine\n",
        expected_hash: &hash,
        overwrite: false,
    };
    let raced = save_file_with(dir.path(), &request, || {
        std::fs::write(&file, b"agent wrote now\n").unwrap();
    });

    assert_eq!(code(raced), ErrorCode::FileConflict);
    assert_eq!(std::fs::read(&file).unwrap(), b"agent wrote now\n");
    assert_eq!(names(dir.path()), ["a.txt"]);
}

#[test]
fn the_mode_bits_of_the_file_survive_a_save() {
    let dir = real_tempdir();
    let hash = put(dir.path(), "run.sh", b"#!/bin/sh\n");
    let file = dir.path().join("run.sh");

    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o750)).unwrap();
    save(dir.path(), "run.sh", "#!/bin/sh\necho\n", &hash).unwrap();

    assert_eq!(
        std::fs::metadata(&file).unwrap().permissions().mode() & 0o7777,
        0o750
    );
}

#[test]
fn a_crlf_file_with_a_bom_round_trips_byte_for_byte_when_one_line_changes() {
    let dir = real_tempdir();
    let disk = b"\xEF\xBB\xBFone\r\ntwo\r\nthree\r\n";
    let hash = put(dir.path(), "a.txt", disk);

    save(dir.path(), "a.txt", "one\n2\nthree\n", &hash).unwrap();

    assert_eq!(
        std::fs::read(dir.path().join("a.txt")).unwrap(),
        b"\xEF\xBB\xBFone\r\n2\r\nthree\r\n"
    );
}

#[test]
fn a_save_sweeps_the_scratch_a_crashed_save_left_in_its_folder() {
    let dir = real_tempdir();
    let hash = put(dir.path(), "a.txt", b"x");

    put(
        dir.path(),
        ".markhor-save-0192f0c4-7b5e-7000-8000-00000000dead",
        b"half",
    );
    save(dir.path(), "a.txt", "y", &hash).unwrap();

    assert_eq!(names(dir.path()), ["a.txt"]);
}
