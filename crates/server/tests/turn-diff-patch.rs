#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use support::checkpoint::{rig, turn, two_turns, write};
use support::turn_diff::{diff_ok, file, patch};
use support::workspace::error_code;

#[tokio::test]
async fn the_list_carries_no_patch_text_so_it_stays_small_on_a_weak_link() {
    let dir = tempfile::tempdir().unwrap();
    let rig = rig(dir.path()).await;
    let (first, _) = two_turns(&rig).await;
    let diff = diff_ok(&rig, first, "end").await;

    for entry in diff["files"].as_array().unwrap() {
        assert!(entry.get("patch").is_none(), "{entry}");
    }
}

#[tokio::test]
async fn a_now_patch_reads_the_snapshot_the_list_named_not_the_folder_after_it() {
    let dir = tempfile::tempdir().unwrap();
    let rig = rig(dir.path()).await;
    let (_, second) = two_turns(&rig).await;

    write(&rig.repo, "README.md", "seen by the list\n");

    let list = diff_ok(&rig, second, "now").await;
    let tree = list["tree"].as_str().unwrap().to_owned();

    write(&rig.repo, "README.md", "changed after the list\n");

    let reply = patch(&rig, second, "now", &format!("path=README.md&tree={tree}")).await;

    assert_eq!(reply.status, 200, "{}", reply.body);

    assert!(
        reply.body.contains("seen by the list") && !reply.body.contains("after the list"),
        "{}",
        reply.body
    );
}

#[tokio::test]
async fn a_patch_request_that_cannot_be_trusted_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let rig = rig(dir.path()).await;
    let (first, _) = two_turns(&rig).await;
    let now = diff_ok(&rig, first, "now").await;
    let tree = now["tree"].as_str().unwrap();
    let zeros = "0".repeat(40);

    let cases = [
        ("end", "path=nope.txt".to_owned(), "not_found", 404),
        ("end", "path=*.md".to_owned(), "not_found", 404),
        ("end", "path=".to_owned(), "invalid", 400),
        ("now", "path=README.md".to_owned(), "invalid", 400),
        ("end", format!("path=README.md&tree={tree}"), "invalid", 400),
        (
            "now",
            "path=README.md&tree=--output%3Dx".to_owned(),
            "invalid",
            400,
        ),
        (
            "now",
            format!("path=README.md&tree={zeros}"),
            "not_found",
            404,
        ),
    ];

    for (to, query, code, status) in cases {
        let reply = patch(&rig, first, to, &query).await;

        assert_eq!(
            (reply.status, error_code(&reply)),
            (status, code.to_owned()),
            "{query}"
        );
    }
}

#[tokio::test]
async fn a_renamed_file_patch_needs_the_old_path_to_read_as_a_rename() {
    let dir = tempfile::tempdir().unwrap();
    let rig = rig(dir.path()).await;

    let run = turn(&rig, |repo| {
        std::fs::rename(repo.join("README.md"), repo.join("MOVED.md")).unwrap();
    })
    .await;

    let diff = diff_ok(&rig, run, "end").await;
    let reply = patch(&rig, run, "end", "path=MOVED.md&old_path=README.md").await;

    assert_eq!(file(&diff, "MOVED.md")["status"], "renamed");
    assert_eq!(file(&diff, "MOVED.md")["old_path"], "README.md");
    assert_eq!(reply.status, 200, "{}", reply.body);
    assert_eq!(reply.value()["patch"]["kind"], "text");
}
