use std::os::unix::fs::symlink;

use super::*;
use crate::files::real_tempdir::real_tempdir;

const PNG: [u8; 12] = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 0, 0, 0, 0];

fn reason(result: Result<ShownFile, McpFailure>) -> String {
    result.unwrap_err().reason().to_owned()
}

#[test]
fn a_link_out_reads_the_same_whether_its_target_exists_or_not() {
    let outside = real_tempdir();
    let dir = real_tempdir();

    std::fs::write(outside.path().join("there.png"), PNG).unwrap();
    symlink(outside.path().join("there.png"), dir.path().join("a.png")).unwrap();
    symlink(outside.path().join("gone.png"), dir.path().join("b.png")).unwrap();
    symlink(outside.path(), dir.path().join("out")).unwrap();

    let there = reason(inspect(dir.path(), "a.png")).replace("a.png", "x");
    let gone = reason(inspect(dir.path(), "b.png")).replace("b.png", "x");
    let there_under = reason(inspect(dir.path(), "out/there.png"));
    let gone_under = reason(inspect(dir.path(), "out/gone.png")).replace("gone", "there");

    assert_eq!(there, gone);
    assert_eq!(
        there,
        "`x` is outside this chat's folder. Save it inside the project and call show_file again."
    );
    assert_eq!(there_under, gone_under);
    assert!(there_under.starts_with("`out/there.png` is outside this chat's folder"));
}

#[test]
fn a_plain_missing_file_still_says_so() {
    let dir = real_tempdir();

    std::fs::write(dir.path().join("a.txt"), "a").unwrap();

    assert_eq!(
        reason(inspect(dir.path(), "a.txt/b.png")),
        "`a.txt/b.png`: no file at that path"
    );
}

#[test]
fn a_symlinked_root_or_ancestor_is_refused() {
    let base = real_tempdir();
    let real = base.path().join("real");

    std::fs::create_dir_all(real.join("sub")).unwrap();
    std::fs::write(real.join("a.txt"), "a").unwrap();
    std::fs::write(real.join("sub/a.txt"), "a").unwrap();
    symlink(&real, base.path().join("root-link")).unwrap();

    assert!(inspect(&real, "a.txt").is_ok());
    assert!(inspect(&base.path().join("root-link"), "a.txt").is_err());
    assert!(inspect(&base.path().join("root-link/sub"), "a.txt").is_err());
}

#[test]
fn the_kind_comes_from_the_descriptor_that_was_checked() {
    let dir = real_tempdir();
    let relative = relative_file("shot.png").unwrap();

    std::fs::write(dir.path().join("shot.png"), PNG).unwrap();
    std::fs::write(dir.path().join("words.txt"), "just words").unwrap();

    let opened = open_regular(dir.path(), Pin::Exact, &relative).unwrap();

    std::fs::rename(dir.path().join("words.txt"), dir.path().join("shot.png")).unwrap();

    let shown = shown_of(opened, &relative, "shot.png").unwrap();

    assert_eq!((shown.kind, shown.size), (ShownKind::Image, 12));
}
