use std::os::unix::fs::symlink;

use super::*;

fn canonical(dir: &tempfile::TempDir) -> PathBuf {
    std::fs::canonicalize(dir.path()).unwrap()
}

fn code(root: &Path, pin: Pin, name: &str) -> ErrorCode {
    open_regular(root, pin, Path::new(name)).err().unwrap().code()
}

#[test]
fn opening_refuses_directories_and_symlink_escapes_but_names_the_real_file() {
    let outside = tempfile::tempdir().unwrap();
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();

    std::fs::create_dir(root.join("sub")).unwrap();
    std::fs::write(root.join("a.txt"), "hi").unwrap();
    std::fs::write(outside.path().join("secret"), "no").unwrap();
    symlink(outside.path().join("secret"), root.join("link")).unwrap();

    let opened = open_regular(root, Pin::Trusted, Path::new("a.txt")).unwrap();

    assert_eq!(opened.resolved, Path::new("a.txt"));
    assert_eq!(opened.metadata.len(), 2);
    assert_eq!(code(root, Pin::Trusted, "sub"), ErrorCode::Invalid);
    assert_eq!(code(root, Pin::Trusted, "link"), ErrorCode::PathOutsideHome);
    assert_eq!(code(root, Pin::Trusted, "none"), ErrorCode::PathNotFound);
}

#[test]
fn a_link_inside_the_root_is_followed_and_the_real_path_is_named() {
    let dir = tempfile::tempdir().unwrap();

    std::fs::create_dir(dir.path().join("real")).unwrap();
    std::fs::write(dir.path().join("real/a.txt"), "hi").unwrap();
    symlink("real", dir.path().join("alias")).unwrap();

    let opened = open_regular(dir.path(), Pin::Trusted, Path::new("alias/a.txt")).unwrap();

    assert_eq!(opened.resolved, Path::new("real/a.txt"));
}

#[test]
fn a_fifo_is_refused_instead_of_blocking_a_worker() {
    let dir = tempfile::tempdir().unwrap();
    let fifo = std::ffi::CString::new(dir.path().join("pipe").to_str().unwrap()).unwrap();

    assert_eq!(unsafe { libc::mkfifo(fifo.as_ptr(), 0o600) }, 0);
    assert_eq!(code(dir.path(), Pin::Trusted, "pipe"), ErrorCode::Invalid);
}

#[test]
fn a_reference_swapped_for_a_link_to_outside_is_refused_not_followed() {
    let outside = tempfile::tempdir().unwrap();
    let holder = tempfile::tempdir().unwrap();
    let reference = canonical(&holder).join("ref");

    std::fs::create_dir(&reference).unwrap();
    std::fs::write(reference.join("a.txt"), "inside").unwrap();
    std::fs::write(outside.path().join("a.txt"), "secret").unwrap();
    std::fs::rename(&reference, canonical(&holder).join("moved")).unwrap();
    symlink(outside.path(), &reference).unwrap();

    assert_eq!(code(&reference, Pin::Exact, "a.txt"), ErrorCode::PathOutsideHome);
}

#[test]
fn a_reference_under_a_swapped_ancestor_is_refused() {
    let outside = tempfile::tempdir().unwrap();
    let holder = tempfile::tempdir().unwrap();
    let base = canonical(&holder);

    std::fs::create_dir_all(outside.path().join("ref")).unwrap();
    std::fs::write(outside.path().join("ref/a.txt"), "secret").unwrap();
    symlink(outside.path(), base.join("up")).unwrap();

    assert_eq!(
        code(&base.join("up/ref"), Pin::Exact, "a.txt"),
        ErrorCode::PathOutsideHome
    );
}

#[test]
fn an_intact_reference_opens_when_pinned() {
    let holder = tempfile::tempdir().unwrap();
    let reference = canonical(&holder);

    std::fs::write(reference.join("a.txt"), "ok").unwrap();

    assert!(open_regular(&reference, Pin::Exact, Path::new("a.txt")).is_ok());
}
