use std::os::unix::fs::symlink;

use super::*;
use crate::files::real_tempdir::real_tempdir;

fn canonical(dir: &tempfile::TempDir) -> PathBuf {
    std::fs::canonicalize(dir.path()).unwrap()
}

fn code(root: &Path, name: &str) -> ErrorCode {
    open_regular(root, Path::new(name)).err().unwrap().code()
}

#[test]
fn opening_refuses_directories_and_symlink_escapes_but_names_the_real_file() {
    let outside = real_tempdir();
    let dir = real_tempdir();
    let root = dir.path();

    std::fs::create_dir(root.join("sub")).unwrap();
    std::fs::write(root.join("a.txt"), "hi").unwrap();
    std::fs::write(outside.path().join("secret"), "no").unwrap();
    symlink(outside.path().join("secret"), root.join("link")).unwrap();

    let opened = open_regular(root, Path::new("a.txt")).unwrap();

    assert_eq!(opened.resolved, Path::new("a.txt"));
    assert_eq!(opened.metadata.len(), 2);
    assert_eq!(code(root, "sub"), ErrorCode::Invalid);
    assert_eq!(code(root, "link"), ErrorCode::PathOutsideHome);
    assert_eq!(code(root, "none"), ErrorCode::PathNotFound);
}

#[test]
fn a_link_inside_the_root_is_followed_and_the_real_path_is_named() {
    let dir = real_tempdir();

    std::fs::create_dir(dir.path().join("real")).unwrap();
    std::fs::write(dir.path().join("real/a.txt"), "hi").unwrap();
    symlink("real", dir.path().join("alias")).unwrap();

    let opened = open_regular(dir.path(), Path::new("alias/a.txt")).unwrap();

    assert_eq!(opened.resolved, Path::new("real/a.txt"));
}

#[test]
fn a_fifo_is_refused_instead_of_blocking_a_worker() {
    let dir = real_tempdir();
    let fifo = std::ffi::CString::new(dir.path().join("pipe").to_str().unwrap()).unwrap();

    assert_eq!(unsafe { libc::mkfifo(fifo.as_ptr(), 0o600) }, 0);
    assert_eq!(code(dir.path(), "pipe"), ErrorCode::Invalid);
}

#[test]
fn a_reference_swapped_for_a_link_to_outside_is_refused_not_followed() {
    let outside = real_tempdir();
    let holder = real_tempdir();
    let reference = canonical(&holder).join("ref");

    std::fs::create_dir(&reference).unwrap();
    std::fs::write(reference.join("a.txt"), "inside").unwrap();
    std::fs::write(outside.path().join("a.txt"), "secret").unwrap();
    std::fs::rename(&reference, canonical(&holder).join("moved")).unwrap();
    symlink(outside.path(), &reference).unwrap();

    assert_eq!(code(&reference, "a.txt"), ErrorCode::PathOutsideHome);
}

#[test]
fn a_reference_under_a_swapped_ancestor_is_refused() {
    let outside = real_tempdir();
    let holder = real_tempdir();
    let base = canonical(&holder);

    std::fs::create_dir_all(outside.path().join("ref")).unwrap();
    std::fs::write(outside.path().join("ref/a.txt"), "secret").unwrap();
    symlink(outside.path(), base.join("up")).unwrap();

    assert_eq!(
        code(&base.join("up/ref"), "a.txt"),
        ErrorCode::PathOutsideHome
    );
}

#[test]
fn an_intact_reference_opens_when_pinned() {
    let holder = real_tempdir();
    let reference = canonical(&holder);

    std::fs::write(reference.join("a.txt"), "ok").unwrap();

    assert!(open_regular(&reference, Path::new("a.txt")).is_ok());
}
