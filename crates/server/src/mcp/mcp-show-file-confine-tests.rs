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
        "`x` is outside this chat's folder. Save or copy the real file inside the project and call show_file again."
    );
    assert_eq!(there_under, gone_under);
    assert!(there_under.starts_with("`out/there.png` is outside this chat's folder"));
}

#[test]
fn a_plain_missing_file_still_says_so() {
    let dir = real_tempdir();

    std::fs::create_dir(dir.path().join("sub")).unwrap();

    assert_eq!(
        reason(inspect(dir.path(), "sub/b.png")),
        "`sub/b.png`: no file at that path"
    );
}

#[test]
fn a_link_back_in_through_an_outside_folder_reveals_nothing() {
    let base = real_tempdir();
    let chat = base.path().join("chat");

    std::fs::create_dir_all(base.path().join("guess")).unwrap();
    std::fs::create_dir(&chat).unwrap();
    std::fs::write(chat.join("known.png"), PNG).unwrap();
    symlink(
        base.path().join("guess/../chat/known.png"),
        chat.join("a.png"),
    )
    .unwrap();
    symlink(
        base.path().join("absent/../chat/known.png"),
        chat.join("b.png"),
    )
    .unwrap();

    let present = reason(inspect(&chat, "a.png")).replace("a.png", "x");
    let absent = reason(inspect(&chat, "b.png")).replace("b.png", "x");

    assert_eq!(present, absent);
    assert!(present.starts_with("`x` is outside this chat's folder"));
}

#[test]
fn links_that_stay_inside_the_folder_are_refused_too() {
    let dir = real_tempdir();

    std::fs::create_dir(dir.path().join("pics")).unwrap();
    std::fs::write(dir.path().join("pics/known.png"), PNG).unwrap();
    symlink("pics/known.png", dir.path().join("alias.png")).unwrap();
    symlink("pics", dir.path().join("pics-link")).unwrap();

    assert!(inspect(dir.path(), "pics/known.png").is_ok());
    assert!(reason(inspect(dir.path(), "alias.png")).starts_with("`alias.png` is outside"));
    assert!(
        reason(inspect(dir.path(), "pics-link/known.png"))
            .starts_with("`pics-link/known.png` is outside")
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

    let opened = open_unlinked(dir.path(), &relative).unwrap();

    std::fs::rename(dir.path().join("words.txt"), dir.path().join("shot.png")).unwrap();

    let shown = shown_of(opened, &relative, "shot.png").unwrap();

    assert_eq!((shown.kind, shown.size), (ShownKind::Image, 12));
}
