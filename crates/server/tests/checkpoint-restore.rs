#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use uuid::Uuid;

use support::checkpoint::{
    digest, files, preview, read, restore, rig, turn, two_turns, undo, write,
};
use support::workspace::error_code;

#[tokio::test]
async fn the_dry_run_lists_only_what_the_rewound_turns_touched_and_writes_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let rig = rig(dir.path()).await;
    let (first, second) = two_turns(&rig).await;

    write(&rig.repo, "mine.txt", "the user's own file\n");

    let before = digest(&rig.repo);
    let both = preview(&rig, first).await;
    let last = preview(&rig, second).await;

    assert_eq!(both.status, 200, "{}", both.body);
    assert_eq!(
        files(&both),
        vec![
            ("README.md".into(), "write".into(), "clean".into()),
            ("new.txt".into(), "delete".into(), "clean".into()),
        ]
    );
    assert_eq!(
        files(&last),
        vec![("README.md".into(), "write".into(), "clean".into())]
    );
    assert_eq!(digest(&rig.repo), before, "a dry run writes nothing");
}

#[tokio::test]
async fn restore_changes_only_those_files_and_keeps_the_users_other_work() {
    let dir = tempfile::tempdir().unwrap();
    let rig = rig(dir.path()).await;
    let (first, _) = two_turns(&rig).await;

    write(&rig.repo, "mine.txt", "the user's own file\n");

    let reply = restore(&rig, first, Uuid::now_v7(), &["README.md", "new.txt"]).await;

    assert_eq!(reply.status, 200, "{}", reply.body);
    assert_eq!(
        read(&rig.repo, "README.md"),
        "hello\n",
        "back to before turn 1"
    );
    assert!(
        !rig.repo.join("new.txt").exists(),
        "a file the turn made is removed"
    );
    assert_eq!(read(&rig.repo, "mine.txt"), "the user's own file\n");
}

#[tokio::test]
async fn unticked_files_stay_and_a_file_you_edited_since_is_marked_changed() {
    let dir = tempfile::tempdir().unwrap();
    let rig = rig(dir.path()).await;
    let (first, _) = two_turns(&rig).await;

    write(&rig.repo, "README.md", "edited by hand after the turn\n");

    let dry = preview(&rig, first).await;

    assert_eq!(
        files(&dry)[0],
        ("README.md".into(), "write".into(), "changed_since".into())
    );

    let reply = restore(&rig, first, Uuid::now_v7(), &["new.txt"]).await;

    assert_eq!(reply.status, 200, "{}", reply.body);
    assert_eq!(
        read(&rig.repo, "README.md"),
        "edited by hand after the turn\n"
    );
    assert!(!rig.repo.join("new.txt").exists());
}

#[tokio::test]
async fn undo_puts_back_the_files_as_they_were_before_the_rewind() {
    let dir = tempfile::tempdir().unwrap();
    let rig = rig(dir.path()).await;
    let (first, _) = two_turns(&rig).await;
    let request = Uuid::now_v7();

    restore(&rig, first, request, &["README.md", "new.txt"]).await;

    let reply = undo(&rig, request).await;

    assert_eq!(reply.status, 200, "{}", reply.body);
    assert_eq!(read(&rig.repo, "README.md"), "turn two\n");
    assert_eq!(read(&rig.repo, "new.txt"), "made by the agent\n");
}

#[tokio::test]
async fn undo_is_refused_once_the_next_turn_has_started() {
    let dir = tempfile::tempdir().unwrap();
    let rig = rig(dir.path()).await;
    let (first, _) = two_turns(&rig).await;
    let request = Uuid::now_v7();

    restore(&rig, first, request, &["new.txt"]).await;
    turn(&rig, |repo| write(repo, "later.txt", "x")).await;

    let reply = undo(&rig, request).await;

    assert_eq!(reply.status, 409);
    assert_eq!(error_code(&reply), "checkpoint_unavailable");
    assert!(!rig.repo.join("new.txt").exists(), "nothing was put back");
}

#[tokio::test]
async fn a_resent_restore_returns_the_first_result_without_running_twice() {
    let dir = tempfile::tempdir().unwrap();
    let rig = rig(dir.path()).await;
    let (first, _) = two_turns(&rig).await;
    let request = Uuid::now_v7();

    restore(&rig, first, request, &["README.md"]).await;
    write(&rig.repo, "README.md", "typed after the rewind\n");

    let again = restore(&rig, first, request, &["README.md"]).await;

    assert_eq!(again.status, 200, "{}", again.body);
    assert_eq!(read(&rig.repo, "README.md"), "typed after the rewind\n");
}
