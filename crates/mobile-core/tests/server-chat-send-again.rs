#![allow(clippy::unwrap_used, clippy::expect_used)]

#[path = "server-flow-kit/server-flow-kit-module.rs"]
mod kit;

use kit::{assistant_texts, open, pair, rows_of, start_with, until};
use markhor_adapter_fake::{Barriers, FakeAdapter, Script, Step};
use markhor_mobile::{ChatHandle, RowBody, SendResolution, SendState};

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
