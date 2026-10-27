#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::time::Duration;

use zenro_adapter_fake::{Barriers, FakeAdapter, Point};
use zenro_contract::block::BlockKind;
use zenro_contract::command::CommandStatus;
use zenro_contract::ids::{CommandId, ConversationId, TransferId};
use zenro_contract::reconcile::Reconciled;

use support::checkpoint::{read, rig, two_turns};
use support::control::reached;
use support::flow::{create_conversation, page, send_new, wait_status};
use support::recovery::{database, hanging_prompt};
use support::rewind::{rewind, shown, undo};
use support::server::TestServer;
use support::workspace::git;

/* the lock a move takes, written the way the move writes it */
fn lock_for_move(dir: &std::path::Path, chat: ConversationId) {
    database(dir)
        .execute(
            "INSERT INTO chat_moves (conversation_id, transfer_id, direction, stage, machine)
             VALUES (?1, ?2, 'to', 'moving', 'mac')",
            [chat.to_string(), TransferId::new_v7().to_string()],
        )
        .unwrap();
}

#[tokio::test]
async fn a_file_backed_undo_cannot_change_a_chat_and_its_files_once_the_move_has_locked_it() {
    let dir = tempfile::tempdir().unwrap();
    let rig = rig(dir.path()).await;

    two_turns(&rig).await;

    let first = page(&rig.client, rig.chat)
        .await
        .blocks
        .into_iter()
        .filter(|block| matches!(block.kind, BlockKind::UserText { .. }))
        .min_by_key(|block| block.ordinal)
        .unwrap();
    let expected = shown(&rig.client, rig.chat).await;
    let id = CommandId::new_v7();
    let files = Some(vec!["README.md", "new.txt"]);

    rewind(
        &rig.client,
        rig.chat,
        id,
        &first.block_id.0,
        expected,
        files,
    )
    .await;
    assert_eq!(read(&rig.repo, "README.md"), "hello\n");
    lock_for_move(dir.path(), rig.chat);

    let undone = undo(&rig.client, rig.chat, &id.to_string()).await;

    assert_eq!(undone.status, 409, "{}", undone.body);
    assert_eq!(read(&rig.repo, "README.md"), "hello\n", "files stayed put");
}

#[tokio::test]
async fn a_late_reconcile_answer_cannot_add_output_to_a_chat_that_is_leaving() {
    let dir = tempfile::tempdir().unwrap();
    let first = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), first.clone());
    let client = server.client();
    let chat = create_conversation(&client).await;
    let command = send_new(&client, chat, &hanging_prompt("hang", false)).await;

    wait_status(&client, chat, command, CommandStatus::Running).await;
    server.crash();

    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();

    wait_status(&client, chat, command, CommandStatus::DispatchUnknown).await;
    lock_for_move(dir.path(), chat);
    adapter.answer_hanging(Reconciled::Completed {
        evidence: "late".to_owned(),
        text: Some("LATE RECOVERED TEXT".to_owned()),
    });
    tokio::time::sleep(Duration::from_millis(500)).await;

    let texts: Vec<String> = page(&client, chat)
        .await
        .blocks
        .iter()
        .filter_map(|block| match &block.kind {
            BlockKind::AssistantText { text, .. } => Some(text.clone()),
            _ => None,
        })
        .collect();

    assert!(texts.iter().all(|text| !text.contains("LATE")), "{texts:?}");
    assert_eq!(
        support::flow::command_status(&client, chat, command).await,
        CommandStatus::DispatchUnknown
    );
}

#[tokio::test]
async fn an_undo_that_passed_its_check_before_the_lock_still_refuses_under_the_folder_lock() {
    let dir = tempfile::tempdir().unwrap();
    let rig = rig(dir.path()).await;

    two_turns(&rig).await;

    let first = page(&rig.client, rig.chat)
        .await
        .blocks
        .into_iter()
        .filter(|block| matches!(block.kind, BlockKind::UserText { .. }))
        .min_by_key(|block| block.ordinal)
        .unwrap();
    let expected = shown(&rig.client, rig.chat).await;
    let id = CommandId::new_v7();
    let files = Some(vec!["README.md", "new.txt"]);

    rewind(
        &rig.client,
        rig.chat,
        id,
        &first.block_id.0,
        expected,
        files,
    )
    .await;
    rig.barriers.arm(Point::AfterUndoHold);

    let text = id.to_string();
    let undoing = undo(&rig.client, rig.chat, &text);
    let locking = async {
        reached(&rig.barriers, Point::AfterUndoHold).await;
        lock_for_move(dir.path(), rig.chat);
        rig.barriers.release(Point::AfterUndoHold);
    };
    let (undone, ()) = tokio::join!(undoing, locking);

    assert_eq!(undone.status, 409, "{}", undone.body);
    assert_eq!(read(&rig.repo, "README.md"), "hello\n", "files stayed put");
}

#[tokio::test]
async fn a_move_that_locks_during_an_undo_reads_the_chat_only_after_the_undo_finished() {
    let dir = tempfile::tempdir().unwrap();
    let rig = rig(dir.path()).await;

    two_turns(&rig).await;

    let bare = dir.path().join("remote.git");

    std::fs::create_dir_all(&bare).unwrap();
    git(&bare, &["init", "-q", "--bare"]);
    git(
        &rig.repo,
        &["remote", "add", "origin", bare.to_str().unwrap()],
    );

    let branch = git(&rig.repo, &["branch", "--show-current"]);

    git(&rig.repo, &["push", "-q", "-u", "origin", &branch]);

    let first = page(&rig.client, rig.chat)
        .await
        .blocks
        .into_iter()
        .filter(|block| matches!(block.kind, BlockKind::UserText { .. }))
        .min_by_key(|block| block.ordinal)
        .unwrap();
    let expected = shown(&rig.client, rig.chat).await;
    let id = CommandId::new_v7();
    let files = Some(vec!["README.md", "new.txt"]);

    rewind(
        &rig.client,
        rig.chat,
        id,
        &first.block_id.0,
        expected,
        files,
    )
    .await;
    rig.barriers.arm(Point::AfterUndoCheck);

    let text = id.to_string();
    let undoing = undo(&rig.client, rig.chat, &text);
    let transfer = TransferId::new_v7();
    let lock_path = format!("/v1/transfers/{transfer}/source/{}/lock", rig.chat);
    let body = serde_json::json!({ "target_name": "mac" });
    let moving = async {
        reached(&rig.barriers, Point::AfterUndoCheck).await;

        let mut locking = Box::pin(rig.client.post(&lock_path, &body));

        tokio::select! {
            _ = &mut locking => panic!("the move read the chat while the undo still held it"),
            () = tokio::time::sleep(Duration::from_millis(400)) => {}
        }

        rig.barriers.release(Point::AfterUndoCheck);

        locking.await
    };
    let (undone, locked) = tokio::join!(undoing, moving);

    assert_eq!(undone.status, 200, "{}", undone.body);
    assert_eq!(locked.status, 200, "{}", locked.body);
    assert_eq!(
        locked.value()["facts"]["moves"]["turns"],
        2,
        "the manifest must show the turns the undo brought back"
    );
}
