use markhor_contract::schedule_task::ScheduleCreator;
use rusqlite::params;

use crate::schedule::guard_facts::moved_on;
use crate::schedule::ops::create_in;
use crate::schedule::task_row::find_task;
use crate::schedule::test_rig::{NOW, body, rig};

/* a resume task, then one chat event after it */
async fn moved_on_after(event_type: &'static str) -> bool {
    let (_dir, store, adapters, chat) = rig().await;

    store
        .write(move |tx| {
            let head: i64 =
                tx.query_row("SELECT COALESCE(MAX(seq), 0) FROM journal", [], |row| {
                    row.get(0)
                })?;
            let (view, _) = create_in(
                tx,
                &adapters,
                &body(chat, true),
                ScheduleCreator::Person,
                NOW,
                Some(head),
            )?;

            tx.execute(
                "INSERT INTO journal (seq, generation, conversation_id, type, envelope)
                 VALUES (?1, 1, ?2, ?3, '{}')",
                params![head + 1, chat.to_string(), event_type],
            )?;

            let task = find_task(tx, view.task_id)?.unwrap();

            moved_on(tx, &task, &chat.to_string())
        })
        .await
        .unwrap()
}

#[tokio::test]
async fn an_agent_or_account_switch_after_the_turn_moves_the_chat_on() {
    assert!(moved_on_after("conversation.agent_switched").await);
}

#[tokio::test]
async fn moving_the_chat_away_or_rewinding_it_moves_the_chat_on() {
    assert!(moved_on_after("conversation.moved_out").await);
    assert!(moved_on_after("conversation.rewound").await);
}

#[tokio::test]
async fn a_settings_change_alone_does_not_move_the_chat_on() {
    assert!(!moved_on_after("conversation.settings_changed").await);
}
