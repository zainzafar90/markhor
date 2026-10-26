use std::sync::Arc;

use rusqlite::params;
use zenro_adapter_fake::{Barriers, FakeAdapter};
use zenro_contract::harness::Harness;
use zenro_contract::ids::{CommandId, ConversationId, ScheduleTaskId};
use zenro_contract::schedule_plan::{Schedule, ScheduleTarget};
use zenro_contract::schedule_run::ScheduleRunState;
use zenro_contract::schedule_task::{CreateScheduleTask, ScheduleCreator, SetScheduleEnabled};

use crate::adapter_select::Adapters;
use crate::schedule::claim::{claim_manual, claim_timer};
use crate::schedule::notice::task_title;
use crate::schedule::ops::{WAITING_FOR_OK, create_task, set_enabled};
use crate::schedule::run_row::prune_runs;
use crate::store::handle::Store;

const NOW: i64 = 1_800_000_000;

async fn rig() -> (tempfile::TempDir, Store, Arc<Adapters>, ConversationId) {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("zenro.sqlite3"))
        .await
        .unwrap();
    let chat = ConversationId::new_v7();
    let adapter = FakeAdapter::new(Barriers::new());
    let adapters = Adapters::new(vec![(Harness::Fake, adapter)]).unwrap();

    store
        .write(move |tx| {
            tx.execute(
                "INSERT INTO conversations (conversation_id, title, cwd, default_model,
                     native_session_id, last_activity_at, harness)
                 VALUES (?1, 'chat', '/tmp', 'default', 'x', 'now', 'fake')",
                params![chat.to_string()],
            )?;

            Ok(())
        })
        .await
        .unwrap();

    (dir, store, Arc::new(adapters), chat)
}

fn body(chat: ConversationId, enabled: bool) -> CreateScheduleTask {
    CreateScheduleTask {
        task_id: ScheduleTaskId::new_v7(),
        name: "Nightly".to_owned(),
        prompt: "go".to_owned(),
        schedule: Schedule::Every { minutes: 15 },
        time_zone: "UTC".to_owned(),
        target: ScheduleTarget::Chat {
            conversation_id: chat,
        },
        enabled,
        catch_up_minutes: 60,
        limit_guard_percent: 95,
    }
}

#[tokio::test]
async fn an_agent_made_task_is_saved_paused_even_when_it_asks_to_be_enabled() {
    let (_dir, store, adapters, chat) = rig().await;
    let (view, _) = create_task(
        &store,
        adapters,
        body(chat, true),
        ScheduleCreator::Agent,
        NOW,
    )
    .await
    .unwrap();

    assert!(!view.enabled);
    assert!(view.next_due_at.is_none());
    assert_eq!(view.created_by, ScheduleCreator::Agent);
    assert_eq!(view.paused_reason.as_deref(), Some(WAITING_FOR_OK));
}

#[tokio::test]
async fn an_agent_made_task_cannot_run_or_be_claimed_until_a_person_enables_it() {
    let (_dir, store, adapters, chat) = rig().await;
    let (view, _) = create_task(
        &store,
        adapters,
        body(chat, true),
        ScheduleCreator::Agent,
        NOW,
    )
    .await
    .unwrap();
    let id = view.task_id;
    let claimed = store
        .write(move |tx| claim_timer(tx, id, NOW + 900, NOW + 901))
        .await
        .unwrap();
    let manual = store.write(move |tx| claim_manual(tx, id, NOW + 901)).await;

    assert!(claimed.is_none(), "a paused task has no timer");
    assert!(manual.is_err(), "run now needs the person's OK first");

    let on = SetScheduleEnabled {
        expected_version: view.version,
        enabled: true,
    };
    let enabled = set_enabled(&store, id, on, NOW).await.unwrap();

    assert!(enabled.enabled && enabled.paused_reason.is_none());
    assert!(
        store
            .write(move |tx| claim_manual(tx, id, NOW + 5))
            .await
            .is_ok()
    );
}

#[tokio::test]
async fn skipped_runs_tell_the_person_once_a_day_per_task() {
    let (_dir, store, adapters, chat) = rig().await;
    let (view, _) = create_task(
        &store,
        adapters,
        body(chat, true),
        ScheduleCreator::Person,
        NOW,
    )
    .await
    .unwrap();
    let id = view.task_id;

    store
        .write(move |tx| {
            tx.execute(
                "INSERT INTO schedule_runs (run_id, task_id, due_at, state, created_at)
                 VALUES ('stuck', ?1, 1, 'running', 1)",
                [id.to_string()],
            )?;

            Ok(())
        })
        .await
        .unwrap();

    let mut notices = Vec::new();

    for at in [NOW + 900, NOW + 1800, NOW + 90_000] {
        let claim = store
            .write(move |tx| {
                let next: i64 = tx.query_row(
                    "SELECT next_due_at FROM schedule_tasks WHERE task_id = ?1",
                    [id.to_string()],
                    |row| row.get(0),
                )?;

                claim_timer(tx, id, next, at)
            })
            .await
            .unwrap()
            .unwrap();

        assert_eq!(claim.run.state, ScheduleRunState::Skipped);
        notices.push(claim.notice.is_some());
    }

    assert_eq!(notices, [true, false, true]);
}

#[tokio::test]
async fn run_now_never_pings_the_person_who_just_pressed_it() {
    let (_dir, store, adapters, chat) = rig().await;
    let (view, _) = create_task(
        &store,
        adapters,
        body(chat, true),
        ScheduleCreator::Person,
        NOW,
    )
    .await
    .unwrap();
    let id = view.task_id;

    store
        .write(move |tx| {
            tx.execute(
                "UPDATE conversations SET archived_at = 'then' WHERE conversation_id = ?1",
                [chat.to_string()],
            )?;

            Ok(())
        })
        .await
        .unwrap();

    let claim = store
        .write(move |tx| claim_manual(tx, id, NOW + 5))
        .await
        .unwrap();

    assert_eq!(claim.run.state, ScheduleRunState::Skipped);
    assert!(claim.notice.is_none());
}

#[tokio::test]
async fn a_run_commands_task_names_its_push_and_an_unknown_command_names_nothing() {
    let (_dir, store, adapters, chat) = rig().await;
    let (view, _) = create_task(
        &store,
        adapters,
        body(chat, true),
        ScheduleCreator::Person,
        NOW,
    )
    .await
    .unwrap();
    let id = view.task_id;
    let command = CommandId::new_v7();

    store
        .write(move |tx| {
            let claim = claim_manual(tx, id, NOW)?;

            tx.execute(
                "UPDATE schedule_runs SET command_id = ?2 WHERE run_id = ?1",
                params![claim.run.run_id.to_string(), command.to_string()],
            )?;

            Ok(())
        })
        .await
        .unwrap();

    let named = store
        .read(move |c| task_title(c, Some(command)))
        .await
        .unwrap();
    let other = store
        .read(|c| task_title(c, Some(CommandId::new_v7())))
        .await
        .unwrap();

    assert_eq!(named.as_deref(), Some("Nightly"));
    assert_eq!(other, None);
}

#[tokio::test]
async fn history_keeps_the_newest_thousand_ended_runs_and_every_open_one() {
    let (_dir, store, adapters, chat) = rig().await;
    let (view, _) = create_task(
        &store,
        adapters,
        body(chat, false),
        ScheduleCreator::Person,
        NOW,
    )
    .await
    .unwrap();
    let id = view.task_id;

    store
        .write(move |tx| {
            for due in 1..=1005_i64 {
                tx.execute(
                    "INSERT INTO schedule_runs (run_id, task_id, due_at, state, created_at, ended_at)
                     VALUES (hex(randomblob(8)), ?1, ?2, 'skipped', ?2, ?2)",
                    params![id.to_string(), due],
                )?;
            }

            tx.execute(
                "INSERT INTO schedule_runs (run_id, task_id, due_at, state, created_at)
                 VALUES ('open', ?1, 0, 'pending', 0)",
                [id.to_string()],
            )?;
            prune_runs(tx, id)?;

            Ok(())
        })
        .await
        .unwrap();

    let (total, open): (i64, i64) = store
        .read(|c| {
            Ok(c.query_row(
                "SELECT COUNT(*), SUM(state = 'pending') FROM schedule_runs",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )?)
        })
        .await
        .unwrap();

    assert_eq!((total, open), (1001, 1));
}
