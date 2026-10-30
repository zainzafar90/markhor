use markhor_contract::ids::ScheduleTaskId;
use markhor_contract::schedule_task::ScheduleCreator;
use rusqlite::{Connection, params};

use crate::op_error::OpError;
use crate::schedule::guard_facts::over_worktree_cap;
use crate::schedule::ops::create_task;
use crate::schedule::run_row::prune_runs;
use crate::schedule::task_row::find_task;
use crate::schedule::test_rig::{NOW, body, rig};

fn own_live_worktree(conn: &Connection, task: ScheduleTaskId, n: i64) -> Result<(), OpError> {
    let chat = format!("c{n}");

    conn.execute(
        "INSERT INTO conversations (conversation_id, title, cwd, default_model,
             native_session_id, last_activity_at, harness)
         VALUES (?1, 'chat', '/tmp', 'default', 'x', 'now', 'fake')",
        [&chat],
    )?;
    conn.execute(
        "INSERT INTO worktrees (worktree_id, project_id, conversation_id, kind, path,
             branch, base_branch, base_commit, state, created_at)
         VALUES (?1, 'p', ?1, 'branch', '/w', 'b', 'main', 'abc', 'active', 'now')",
        [&chat],
    )?;
    conn.execute(
        "INSERT INTO schedule_runs (run_id, task_id, due_at, state, conversation_id,
             created_at, ended_at)
         VALUES (?1, ?2, ?3, 'done', ?1, ?3, ?3)",
        params![chat, task.to_string(), n + 1],
    )?;

    Ok(())
}

#[tokio::test]
async fn pruning_history_keeps_the_runs_that_own_a_live_worktree() {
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
            tx.execute(
                "INSERT INTO projects (project_id, name, path, default_harness, created_at,
                     last_active_at)
                 VALUES ('p', 'p', '/tmp', 'fake', 'now', 'now')",
                [],
            )?;

            for n in 0..5 {
                own_live_worktree(tx, id, n)?;
            }

            for due in 100..1105_i64 {
                tx.execute(
                    "INSERT INTO schedule_runs (run_id, task_id, due_at, state, created_at,
                         ended_at)
                     VALUES (hex(randomblob(8)), ?1, ?2, 'skipped', ?2, ?2)",
                    params![id.to_string(), due],
                )?;
            }

            prune_runs(tx, id, NOW)
        })
        .await
        .unwrap();

    let capped = store
        .read(move |c| over_worktree_cap(c, &find_task(c, id)?.unwrap()))
        .await
        .unwrap();

    assert!(capped, "five live worktrees must still count");
}
