#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_contract::ids::TerminalId;
use markhor_contract::reply::{ErrorCode, ErrorReply};
use markhor_contract::terminal::TerminalReply;
use serde_json::json;

use support::terminal::{Shell, Watch, chat, list, open};
use support::terminal_world::{server, terminal_client};

#[tokio::test]
async fn a_terminal_starts_in_the_chats_folder_with_only_the_markers_markhor_sets() {
    let root = tempfile::tempdir().unwrap();
    let server = server(&root);
    let client = terminal_client(&server);
    let (chat_id, folder) = chat(&client, &server, "site").await;
    let mut shell = Shell::start(&client, chat_id).await;
    let mut watch = Watch::open(&client, shell.id, None).await;
    let line =
        "pwd -P; echo T=$TERM; echo O=$MARKHOR_ORIGIN; env | grep -c MARKHOR_; echo end-$((1+1))\n";

    shell.type_text(&client, line).await;

    let seen = watch.until("end-2\r\n").await;

    assert!(seen.contains(folder.to_str().unwrap()), "{seen}");
    assert!(seen.contains("T=xterm-256color"), "{seen}");
    assert!(seen.contains(&format!("O={chat_id}\r\n")), "{seen}");
    assert!(
        seen.contains("\n2\r\n"),
        "only the root and origin markers: {seen}"
    );
}

#[tokio::test]
async fn a_folder_shell_or_env_sent_by_the_client_is_refused_not_ignored() {
    let root = tempfile::tempdir().unwrap();
    let server = server(&root);
    let client = terminal_client(&server);
    let (chat_id, _) = chat(&client, &server, "site").await;

    for extra in [
        ("cwd", json!("/")),
        ("shell", json!("/bin/zsh")),
        ("env", json!({"A": "1"})),
    ] {
        let mut body = json!({ "terminal_id": TerminalId::new_v7(), "cols": 80, "rows": 24 });

        body[extra.0] = extra.1;

        let path = format!("/v1/conversations/{chat_id}/terminals");

        assert_eq!(client.post(&path, &body).await.status, 400, "{}", extra.0);
    }

    assert!(list(&client, chat_id).await.terminals.is_empty());
}

#[tokio::test]
async fn a_retried_open_replays_and_the_fifth_terminal_of_a_chat_is_refused_not_cut() {
    let root = tempfile::tempdir().unwrap();
    let server = server(&root);
    let client = terminal_client(&server);
    let (chat_id, _) = chat(&client, &server, "site").await;
    let first = TerminalId::new_v7();

    assert_eq!(open(&client, chat_id, first).await.status, 201);

    let again = open(&client, chat_id, first).await;

    assert_eq!(again.status, 200);
    assert!(again.json::<TerminalReply>().replayed);

    for _ in 0..3 {
        assert_eq!(
            open(&client, chat_id, TerminalId::new_v7()).await.status,
            201
        );
    }

    let fifth = open(&client, chat_id, TerminalId::new_v7()).await;

    assert_eq!(fifth.status, 409, "{}", fifth.body);
    assert_eq!(fifth.json::<ErrorReply>().error, ErrorCode::TerminalLimit);
    assert_eq!(list(&client, chat_id).await.terminals.len(), 4);
}

#[tokio::test]
async fn the_server_wide_cap_refuses_a_thirteenth_terminal() {
    let root = tempfile::tempdir().unwrap();
    let server = server(&root);
    let client = terminal_client(&server);

    for name in ["a", "b", "c"] {
        let (chat_id, _) = chat(&client, &server, name).await;

        for _ in 0..4 {
            assert_eq!(
                open(&client, chat_id, TerminalId::new_v7()).await.status,
                201
            );
        }
    }

    let (extra, _) = chat(&client, &server, "d").await;
    let refused = open(&client, extra, TerminalId::new_v7()).await;

    assert_eq!(refused.status, 409, "{}", refused.body);
}

#[tokio::test]
async fn a_terminal_id_used_for_another_chat_conflicts() {
    let root = tempfile::tempdir().unwrap();
    let server = server(&root);
    let client = terminal_client(&server);
    let (one, _) = chat(&client, &server, "a").await;
    let (two, _) = chat(&client, &server, "b").await;
    let id = TerminalId::new_v7();

    open(&client, one, id).await;

    assert_eq!(open(&client, two, id).await.status, 409);
}
