use std::ffi::OsStr;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::Path;

use crate::files::write_facts::Kind;
use crate::files::write_path::{Located, locate};
use crate::files::write_remove::is_scratch_path;
use crate::files::write_safe::{Access, Purpose, Staged};

const KEEP: Access = Access {
    exact: None,
    created: 0o666,
};

fn put(at: &Located, text: &str) -> std::io::Result<()> {
    Staged::file(at, text.as_bytes(), Purpose::Save, KEEP)?.commit()
}

fn names(dir: &Path) -> Vec<String> {
    let mut found: Vec<String> = std::fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();

    found.sort();

    found
}

#[test]
fn a_folder_swapped_for_a_link_after_it_was_opened_cannot_redirect_the_write() {
    let outside = tempfile::tempdir().unwrap();
    let root = tempfile::tempdir().unwrap();

    std::fs::create_dir(root.path().join("sub")).unwrap();

    let at = locate(root.path(), "sub/a.txt", false).unwrap();

    std::fs::rename(root.path().join("sub"), root.path().join("moved")).unwrap();
    symlink(outside.path(), root.path().join("sub")).unwrap();
    put(&at, "inside\n").unwrap();

    assert!(names(outside.path()).is_empty());
    assert_eq!(
        std::fs::read_to_string(root.path().join("moved/a.txt")).unwrap(),
        "inside\n"
    );
}

#[test]
fn the_mode_of_the_replaced_file_is_kept() {
    let root = tempfile::tempdir().unwrap();

    for mode in [0o755, 0o640, 0o444] {
        let file = root.path().join(format!("m{mode:o}"));

        std::fs::write(&file, "old").unwrap();
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(mode)).unwrap();
        put(
            &locate(root.path(), &format!("m{mode:o}"), false).unwrap(),
            "new",
        )
        .unwrap();

        assert_eq!(std::fs::read_to_string(&file).unwrap(), "new");
        assert_eq!(
            std::fs::metadata(&file).unwrap().permissions().mode() & 0o7777,
            mode
        );
    }
}

#[test]
fn an_exact_mode_wins_over_the_replaced_file() {
    let root = tempfile::tempdir().unwrap();
    let file = root.path().join("a");

    std::fs::write(&file, "old").unwrap();
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o600)).unwrap();

    let at = locate(root.path(), "a", false).unwrap();
    let exact = Access {
        exact: Some(0o750),
        created: 0o666,
    };

    Staged::file(&at, b"new", Purpose::Restore, exact)
        .unwrap()
        .commit()
        .unwrap();

    assert_eq!(
        std::fs::metadata(&file).unwrap().permissions().mode() & 0o7777,
        0o750
    );
}

#[test]
fn a_new_file_is_not_executable_unless_asked() {
    let root = tempfile::tempdir().unwrap();

    put(&locate(root.path(), "n.txt", false).unwrap(), "x").unwrap();

    let mode = std::fs::metadata(root.path().join("n.txt"))
        .unwrap()
        .permissions()
        .mode();

    assert_eq!(mode & 0o111, 0);
}

#[test]
fn a_final_symlink_is_replaced_and_never_followed() {
    let outside = tempfile::tempdir().unwrap();
    let root = tempfile::tempdir().unwrap();

    std::fs::write(outside.path().join("secret"), "keep").unwrap();
    symlink(outside.path().join("secret"), root.path().join("link")).unwrap();
    put(&locate(root.path(), "link", false).unwrap(), "mine").unwrap();

    assert_eq!(
        std::fs::read_to_string(outside.path().join("secret")).unwrap(),
        "keep"
    );
    assert!(!root.path().join("link").is_symlink());
    assert_eq!(
        std::fs::read_to_string(root.path().join("link")).unwrap(),
        "mine"
    );
}

#[test]
fn a_discarded_write_leaves_the_target_and_no_scratch() {
    let root = tempfile::tempdir().unwrap();

    std::fs::write(root.path().join("a"), "old").unwrap();

    let at = locate(root.path(), "a", false).unwrap();

    Staged::file(&at, b"new", Purpose::Save, KEEP)
        .unwrap()
        .discard()
        .unwrap();

    assert_eq!(names(root.path()), ["a"]);
    assert_eq!(
        std::fs::read_to_string(root.path().join("a")).unwrap(),
        "old"
    );
}

#[test]
fn a_dropped_write_cleans_its_scratch_up() {
    let root = tempfile::tempdir().unwrap();
    let at = locate(root.path(), "a", false).unwrap();

    drop(Staged::file(&at, b"new", Purpose::Save, KEEP).unwrap());

    assert!(names(root.path()).is_empty());
}

#[test]
fn scratch_sits_beside_the_target_until_the_rename() {
    let root = tempfile::tempdir().unwrap();
    let at = locate(root.path(), "a", false).unwrap();
    let staged = Staged::file(&at, b"new", Purpose::Save, KEEP).unwrap();

    assert_eq!(names(root.path()).len(), 1);
    assert!(is_scratch_path(&names(root.path())[0]));

    staged.commit().unwrap();

    assert_eq!(names(root.path()), ["a"]);
}

#[test]
fn a_symlink_can_be_staged_and_replaces_the_target() {
    let root = tempfile::tempdir().unwrap();
    let at = locate(root.path(), "l", false).unwrap();

    Staged::symlink(&at, OsStr::new("elsewhere"), Purpose::Restore)
        .unwrap()
        .commit()
        .unwrap();

    assert_eq!(
        std::fs::read_link(root.path().join("l")).unwrap(),
        Path::new("elsewhere")
    );
    assert_eq!(at.dir.facts(&at.name).unwrap().unwrap().kind, Kind::Symlink);
}
