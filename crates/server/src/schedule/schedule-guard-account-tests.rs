use markhor_contract::ids::{ConversationId, ProjectId};
use markhor_contract::schedule_plan::ScheduleTarget;
use markhor_contract::schedule_task::ScheduleCreator;
use markhor_contract::write::ConversationMode;
use rusqlite::{Connection, params};

use crate::schedule::guards::{Skip, check_guards};
use crate::schedule::ops::create_task;
use crate::schedule::task_row::find_task;
use crate::schedule::test_rig::{NOW, body, rig};
use crate::store::handle::Store;

const ACCOUNT: &str = "01920000-0000-7000-8000-0000000000a1";

fn limits(used: f64) -> String {
    serde_json::json!({
        "harness": "fake",
        "windows": [{ "id": "5h", "label": "5 hour", "used_fraction": used,
                      "resets_at": "2999-01-01T00:00:00Z" }],
        "plan": null,
        "observed_at": "2026-10-26T08:00:00Z",
    })
    .to_string()
}

fn add_account(conn: &Connection, chat: ConversationId) -> rusqlite::Result<()> {
    conn.execute(
        "INSERT INTO accounts (account_id, harness, label, folder, created_at)
         VALUES (?1, 'claude', 'work', '/tmp/work', 'now')",
        [ACCOUNT],
    )?;
    conn.execute(
        "UPDATE conversations SET account_id = ?2 WHERE conversation_id = ?1",
        params![chat.to_string(), ACCOUNT],
    )?;

    Ok(())
}

async fn verdict(store: &Store, task: markhor_contract::ids::ScheduleTaskId) -> Option<Skip> {
    store
        .read(move |c| check_guards(c, &find_task(c, task)?.unwrap(), NOW))
        .await
        .unwrap()
}

async fn account_chat() -> (
    tempfile::TempDir,
    Store,
    markhor_contract::ids::ScheduleTaskId,
) {
    let (dir, store, adapters, chat) = rig().await;
    let (view, _) = create_task(
        &store,
        adapters,
        body(chat, false),
        ScheduleCreator::Person,
        NOW,
    )
    .await
    .unwrap();

    store
        .write(move |tx| Ok(add_account(tx, chat)?))
        .await
        .unwrap();

    (dir, store, view.task_id)
}

#[tokio::test]
async fn a_full_default_account_does_not_block_a_chat_on_another_account() {
    let (_dir, store, task) = account_chat().await;

    store
        .write(|tx| {
            tx.execute(
                "INSERT INTO agent_limits (harness, account_id, limits) VALUES ('fake', '', ?1)",
                [limits(0.99)],
            )?;

            Ok(())
        })
        .await
        .unwrap();

    assert_eq!(verdict(&store, task).await, None);
}

#[tokio::test]
async fn the_chats_own_account_limit_skips_the_run() {
    let (_dir, store, task) = account_chat().await;

    store
        .write(|tx| {
            tx.execute(
                "INSERT INTO agent_limits (harness, account_id, limits) VALUES ('fake', ?1, ?2)",
                params![ACCOUNT, limits(0.99)],
            )?;

            Ok(())
        })
        .await
        .unwrap();

    assert_eq!(verdict(&store, task).await, Some(Skip::LimitNearlyUsed));
}

async fn end_signed_out(store: &Store, account: Option<&'static str>) {
    store
        .write(move |tx| {
            tx.execute(
                "INSERT INTO conversations (conversation_id, title, cwd, default_model,
                     native_session_id, last_activity_at, harness, account_id)
                 VALUES ('other', 't', '/tmp', 'default', 'x', 'now', 'fake', ?1)",
                [account],
            )?;
            tx.execute(
                "INSERT INTO journal (seq, generation, conversation_id, type, envelope)
                 VALUES ((SELECT COALESCE(MAX(seq), 0) + 1 FROM journal), 1, 'other',
                         'run.ended', '{\"data\":{\"reason\":\"signed_out\"}}')",
                [],
            )?;

            Ok(())
        })
        .await
        .unwrap();
}

#[tokio::test]
async fn another_accounts_sign_out_does_not_block_this_chat() {
    let (_dir, store, task) = account_chat().await;

    end_signed_out(&store, None).await;

    assert_eq!(verdict(&store, task).await, None);
}

#[tokio::test]
async fn the_chats_own_account_signing_out_skips_the_run() {
    let (_dir, store, task) = account_chat().await;

    end_signed_out(&store, Some(ACCOUNT)).await;

    assert_eq!(verdict(&store, task).await, Some(Skip::SignedOut));
}

#[tokio::test]
async fn a_signed_out_project_default_account_skips_a_new_chat_task() {
    let (_dir, store, task) = account_chat().await;
    let project = ProjectId::new_v7();
    let target = ScheduleTarget::NewChat {
        project_id: project,
        mode: ConversationMode::InFolder,
        harness: None,
        acp_agent: None,
        model: None,
        effort: None,
    };

    store
        .write(move |tx| {
            tx.execute(
                "INSERT INTO projects (project_id, name, path, default_harness, created_at,
                     last_active_at, default_account_id)
                 VALUES (?1, 'p', '/tmp', 'claude', 'now', 'now', ?2)",
                params![project.to_string(), ACCOUNT],
            )?;
            tx.execute(
                "UPDATE schedule_tasks SET target = ?2 WHERE task_id = ?1",
                params![task.to_string(), serde_json::to_string(&target).unwrap()],
            )?;

            Ok(())
        })
        .await
        .unwrap();
    end_signed_out(&store, Some(ACCOUNT)).await;
    store
        .write(|tx| {
            tx.execute(
                "UPDATE conversations SET harness = 'claude' WHERE conversation_id = 'other'",
                [],
            )?;

            Ok(())
        })
        .await
        .unwrap();

    assert_eq!(verdict(&store, task).await, Some(Skip::SignedOut));
}
