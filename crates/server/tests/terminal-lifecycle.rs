#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::time::Duration;

use markhor_contract::terminal::{EndReason, TerminalEnd, TerminalReply};
use serde_json::json;

use markhor_contract::ids::TerminalId;

use support::terminal::{Shell, Watch, chat, list, open};
use support::terminal_world::{gone, server, start_job, terminal_client};
use support::workspace::{git, home, make_repo, open_project, worktree_chat};

#[tokio::test]
async fn close_ends_a_background_job_and_the_stream_says_closed() {
    let root = tempfile::tempdir().unwrap();
    let server = server(&root);
    let client = terminal_client(&server);
    let (chat_id, _) = chat(&client, &server, "site").await;
    let mut shell = Shell::start(&client, chat_id).await;
    let mut watch = Watch::open(&client, shell.id, None).await;
    let job = start_job(&client, &mut shell, &mut watch).await;
    let closed = shell.close(&client).await;
    let ended = watch.until_event("ended").await;
    let end: TerminalEnd = serde_json::from_str(&ended.data).unwrap();

    assert_eq!(closed.status, 200, "{}", closed.body);
    assert_eq!(
        closed
            .json::<TerminalReply>()
            .terminal
            .ended
            .map(|e| e.reason),
        Some(EndReason::Closed)
    );
    assert_eq!(end.reason, EndReason::Closed);
    assert!(gone(job).await, "sleep 999 & outlived Close");
    assert!(list(&client, chat_id).await.terminals.is_empty());
}

#[tokio::test]
async fn a_shell_running_a_command_is_listed_busy_and_an_idle_one_is_not() {
    let root = tempfile::tempdir().unwrap();
    let server = server(&root);
    let client = terminal_client(&server);
    let (chat_id, _) = chat(&client, &server, "site").await;
    let mut shell = Shell::start(&client, chat_id).await;
    let mut watch = Watch::open(&client, shell.id, None).await;

    shell.type_text(&client, "echo up-$((1+1))\n").await;
    watch.until("up-2\r\n").await;

    let idle = list(&client, chat_id).await.terminals[0].busy;

    shell.type_text(&client, "sleep 30\n").await;
    tokio::time::sleep(Duration::from_millis(600)).await;

    let busy = list(&client, chat_id).await.terminals[0].busy;

    shell.close(&client).await;
    assert!(!idle);
    assert!(busy);
}

#[tokio::test]
async fn a_shell_that_exits_stays_listed_as_ended_with_no_content_until_dismissed() {
    let root = tempfile::tempdir().unwrap();
    let server = server(&root);
    let client = terminal_client(&server);
    let (chat_id, _) = chat(&client, &server, "site").await;
    let mut shell = Shell::start(&client, chat_id).await;
    let mut watch = Watch::open(&client, shell.id, None).await;

    shell
        .type_text(&client, "echo secret-$((6*7)); exit 3\n")
        .await;

    let ended = watch.until_event("ended").await;
    let end: TerminalEnd = serde_json::from_str(&ended.data).unwrap();
    let mut late = Watch::open(&client, shell.id, None).await;
    let frame = late.frame(Duration::from_secs(5)).await.unwrap();
    let listed = list(&client, chat_id).await.terminals;

    assert_eq!((end.reason, end.exit_code), (EndReason::Exited, Some(3)));
    assert_eq!(frame.event.as_deref(), Some("ended"));
    assert!(late.seen.is_empty(), "an ended shell keeps no content");
    assert_eq!(listed[0].ended.map(|e| e.exit_code), Some(Some(3)));

    shell.close(&client).await;
    assert!(list(&client, chat_id).await.terminals.is_empty());
}

#[tokio::test]
async fn archiving_the_chat_ends_its_terminals_and_their_jobs() {
    let root = tempfile::tempdir().unwrap();
    let server = server(&root);
    let client = terminal_client(&server);
    let (chat_id, _) = chat(&client, &server, "site").await;
    let mut shell = Shell::start(&client, chat_id).await;
    let mut watch = Watch::open(&client, shell.id, None).await;
    let job = start_job(&client, &mut shell, &mut watch).await;
    let archived = client
        .post(&format!("/v1/conversations/{chat_id}/archive"), &json!({}))
        .await;
    let ended = watch.until_event("ended").await;
    let end: TerminalEnd = serde_json::from_str(&ended.data).unwrap();

    assert_eq!(archived.status, 200, "{}", archived.body);
    assert_eq!(end.reason, EndReason::ChatArchived);
    assert!(gone(job).await);
    assert!(list(&client, chat_id).await.terminals.is_empty());
}

#[tokio::test]
async fn archiving_ends_the_terminals_even_when_removing_the_worktree_fails() {
    let root = tempfile::tempdir().unwrap();
    let server = server(&root);
    let client = terminal_client(&server);
    let repo = make_repo(&home(&server).join("site"));
    let project = open_project(&client, &repo).await;
    let (chat_id, created) = worktree_chat(&client, project).await;
    let folder = created["cwd"].as_str().unwrap().to_owned();
    let shell = Shell::start(&client, chat_id).await;
    let mut watch = Watch::open(&client, shell.id, None).await;

    git(&repo, &["worktree", "lock", &folder]);

    let archived = client
        .post(
            &format!("/v1/conversations/{chat_id}/archive"),
            &json!({ "remove_worktree": true }),
        )
        .await;
    let ended = watch.until_event("ended").await;
    let end: TerminalEnd = serde_json::from_str(&ended.data).unwrap();

    assert!(archived.status >= 400, "{}", archived.body);
    assert_eq!(end.reason, EndReason::ChatArchived);
}

#[tokio::test]
async fn a_graceful_server_stop_ends_every_shell_and_its_jobs() {
    let root = tempfile::tempdir().unwrap();
    let server = server(&root);
    let client = terminal_client(&server);
    let (chat_id, _) = chat(&client, &server, "site").await;
    let mut shell = Shell::start(&client, chat_id).await;
    let mut watch = Watch::open(&client, shell.id, None).await;
    let job = start_job(&client, &mut shell, &mut watch).await;

    server.stop();

    assert!(gone(job).await, "a job outlived the server");
}

#[tokio::test]
async fn a_chat_whose_folder_is_gone_refuses_a_new_terminal_but_keeps_the_live_one() {
    let root = tempfile::tempdir().unwrap();
    let server = server(&root);
    let client = terminal_client(&server);
    let (chat_id, folder) = chat(&client, &server, "site").await;
    let mut shell = Shell::start(&client, chat_id).await;
    let mut watch = Watch::open(&client, shell.id, None).await;

    std::fs::remove_dir_all(&folder).unwrap();

    let refused = open(&client, chat_id, TerminalId::new_v7()).await;

    shell.type_text(&client, "echo alive-$((4+4))\n").await;
    watch.until("alive-8\r\n").await;

    assert_eq!(refused.status, 404, "{}", refused.body);
    assert!(refused.body.contains("folder"));
}
