#![allow(clippy::unwrap_used, clippy::expect_used)]

#[path = "server-flow-kit/mod.rs"]
mod kit;

use std::sync::Arc;

use kit::{assistant_texts, pair, rows_of, start, start_with, until};
use serde_json::json;
use zenro_adapter_fake::{Barriers, FakeAdapter, Script, Step};
use zenro_mobile::{
    ChatHandle, ConnectionState, CoreError, RichBlock, RowBody, SendMode, SendResolution,
    SendState, ZenroClient,
};

async fn open(client: &ZenroClient, id: &str) -> Arc<ChatHandle> {
    until("the chat in the list", || {
        client.open_chat(id.to_owned()).ok().map(|_| ())
    })
    .await;

    client.open_chat(id.to_owned()).unwrap()
}

fn command(text: &str) -> serde_json::Value {
    json!({ "command_id": zenro_contract::ids::CommandId::new_v7().to_string(), "kind": "queue_next",
            "text": text, "settings": { "model": null } })
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn open_send_tools_stop_queue_and_resume_against_the_fake_agent() {
    let dir = tempfile::tempdir().unwrap();
    let (_server, owner) = start(dir.path()).await;
    let waiting = owner.chat("needs a tool").await;
    let done = owner.chat("say hello").await;
    let cache = tempfile::tempdir().unwrap();
    let (client, _vault) = pair(&owner, cache.path()).await;
    let chat = open(&client, &done).await;

    until("the first reply", || {
        assistant_texts(&chat)
            .iter()
            .any(|t| t.contains("hello"))
            .then_some(())
    })
    .await;

    /* send: tools group, reasoning and markdown become rows; the local row keeps its key */
    let receipt = chat
        .send("show me".into(), vec![], SendMode::Queue, None)
        .await
        .unwrap();

    until("the rich reply", || {
        assistant_texts(&chat)
            .iter()
            .any(|t| t.contains("Done with"))
            .then_some(())
    })
    .await;

    let rows = rows_of(&chat);
    let group = rows.iter().find_map(|row| match &row.body {
        RowBody::ToolGroup { title, tools, .. } => Some((title.clone(), tools.len())),
        _ => None,
    });

    assert_eq!(group, Some(("Ran 1 command · read 1 file".to_owned(), 2)));
    assert!(rows.iter().any(|row| matches!(&row.body, RowBody::Reasoning { summary, .. } if summary == "Checking the files")));
    assert!(rows.iter().any(|row| matches!(&row.body, RowBody::Assistant { blocks, .. } if blocks.iter().any(|b| matches!(b, RichBlock::List { .. })))));
    assert!(chat.row(format!("cmd:{}", receipt.command_id)).is_some());
    assert_eq!(chat.rows_since(0).keys, chat.row_keys());
    until("the context ring", || {
        (chat.header().unwrap().context_percent == Some(50)).then_some(())
    })
    .await;

    let tool = rows.iter().find_map(|row| match &row.body {
        RowBody::ToolGroup { tools, .. } => tools.first().map(|each| each.key.clone()),
        _ => None,
    });
    let detail = chat.tool_detail(tool.unwrap()).await.unwrap();

    assert_eq!(detail.name, "Bash");
    assert!(detail.input.contains("ls -la"));

    /* stop and queue on the chat that waits for an approval */
    let busy = open(&client, &waiting).await;

    until("the running turn", || {
        busy.composer_state(String::new(), 0).unwrap().stop_run_id
    })
    .await;

    let run = busy
        .composer_state(String::new(), 0)
        .unwrap()
        .stop_run_id
        .unwrap();

    assert!(matches!(
        busy.stop("not-the-run".into()).await,
        Err(CoreError::RunChanged)
    ));
    assert!(matches!(
        busy.send("x".into(), vec![], SendMode::Steer, None).await,
        Err(CoreError::RunChanged)
    ));

    let queued = busy
        .send(
            "after this".into(),
            vec![],
            SendMode::Queue,
            Some(run.clone()),
        )
        .await
        .unwrap();

    until("the queued message", || {
        busy.composer_state(String::new(), 0)
            .unwrap()
            .queued
            .iter()
            .any(|item| item.command_id == queued.command_id)
            .then_some(())
    })
    .await;
    busy.remove_queued(queued.command_id.clone()).unwrap();
    until("the queue to empty", || {
        busy.composer_state(String::new(), 0)
            .unwrap()
            .queued
            .is_empty()
            .then_some(())
    })
    .await;
    busy.stop(run).await.unwrap();
    until("the run to stop", || {
        (!busy.composer_state(String::new(), 0).unwrap().running).then_some(())
    })
    .await;
    until("the header to leave Working", || {
        (busy.header().unwrap().status != zenro_mobile::CardStatus::Working).then_some(())
    })
    .await;

    /* resume after a drop: what happened while suspended arrives on resume */
    client.suspend();
    owner
        .post(
            &format!("/v1/conversations/{done}/commands"),
            command("while away"),
        )
        .await;
    client.resume();
    until("the message sent while away", || {
        rows_of(&chat)
            .iter()
            .any(|row| matches!(&row.body, RowBody::User { text, .. } if text == "while away"))
            .then_some(())
    })
    .await;
    assert_eq!(client.connection_state(), ConnectionState::Connected);
}

fn user_rows(chat: &ChatHandle) -> Vec<(String, SendState)> {
    rows_of(chat)
        .iter()
        .filter_map(|row| match &row.body {
            RowBody::User {
                state, command_id, ..
            } => command_id.clone().map(|id| (id, *state)),
            _ => None,
        })
        .collect()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn send_again_after_a_dispatch_unknown_cancels_it_and_runs_the_text_once() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());

    adapter.push_script(Script::new().step(Step::CrashBeforeOutput));
    adapter.push_script(Script::new().session().text("second try").completed());
    adapter.push_script(Script::new().session().text("never used").completed());

    let (_server, owner) = start_with(dir.path(), adapter.clone()).await;
    let id = owner.chat("unclear").await;
    let cache = tempfile::tempdir().unwrap();
    let (client, _vault) = pair(&owner, cache.path()).await;
    let chat = open(&client, &id).await;
    let unknown = until("the unknown row", || {
        user_rows(&chat)
            .into_iter()
            .find(|(_, state)| *state == SendState::DispatchUnknown)
    })
    .await
    .0;
    let (first, second) = tokio::join!(
        chat.resolve_send(unknown.clone(), SendResolution::SendAsNew),
        chat.resolve_send(unknown.clone(), SendResolution::SendAsNew),
    );

    assert!(
        first.is_ok() && second.is_ok(),
        "both taps get the one new command"
    );
    until("the old row cancelled and the second run done", || {
        let rows = user_rows(&chat);
        let cancelled = rows
            .iter()
            .any(|(row, state)| *row == unknown && *state == SendState::Cancelled);

        (cancelled && rows.len() == 2 && adapter.starts().len() == 2).then_some(())
    })
    .await;
    until("the second reply", || {
        assistant_texts(&chat)
            .iter()
            .any(|text| text.contains("second try"))
            .then_some(())
    })
    .await;
    tokio::time::sleep(std::time::Duration::from_millis(500)).await;

    assert_eq!(adapter.starts().len(), 2, "send again ran the text once");
    assert_eq!(user_rows(&chat).len(), 2);
}
