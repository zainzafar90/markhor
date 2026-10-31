use markhor_contract::ids::ConversationId;
use markhor_contract::project_script::{SETUP_SCRIPT, ScriptRun, ScriptRunStatus};
use markhor_contract::worktree_setup::{SetupStage, SetupStep, StageStatus, WorktreeSetup};
use rusqlite::{Connection, OptionalExtension, params};

use crate::op_error::OpError;
use crate::scripts::store::latest_runs;
use crate::store::open::EnvironmentMeta;
use crate::worktree::env_copy::CopyReport;

/* none: nothing was asked to copy */
pub fn save_copy(
    conn: &Connection,
    conversation: ConversationId,
    report: Option<&CopyReport>,
) -> Result<(), OpError> {
    let (status, detail) = match report {
        None => ("skipped", None),
        Some(report) if report.copied.is_empty() && report.skipped.is_empty() => ("skipped", None),
        Some(report) if report.skipped.is_empty() => ("succeeded", report.detail()),
        Some(report) => ("failed", report.detail()),
    };

    conn.execute(
        "INSERT INTO worktree_setup_steps (conversation_id, stage, status, detail)
         VALUES (?1, 'copy_files', ?2, ?3)
         ON CONFLICT (conversation_id, stage)
         DO UPDATE SET status = excluded.status, detail = excluded.detail",
        params![conversation.to_string(), status, detail],
    )?;

    Ok(())
}

fn copy_step(conn: &Connection, conversation: ConversationId) -> Result<SetupStep, OpError> {
    let row: Option<(String, Option<String>)> = conn
        .query_row(
            "SELECT status, detail FROM worktree_setup_steps
             WHERE conversation_id = ?1 AND stage = 'copy_files'",
            params![conversation.to_string()],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?;
    let (status, detail) = row.unwrap_or_else(|| ("skipped".to_owned(), None));

    Ok(SetupStep {
        stage: SetupStage::CopyFiles,
        status: parse_status(&status),
        detail,
    })
}

fn parse_status(text: &str) -> StageStatus {
    match text {
        "pending" => StageStatus::Pending,
        "running" => StageStatus::Running,
        "succeeded" => StageStatus::Succeeded,
        "failed" => StageStatus::Failed,
        "cancelled" => StageStatus::Cancelled,
        _ => StageStatus::Skipped,
    }
}

fn script_status(run: &ScriptRun) -> StageStatus {
    match run.status {
        ScriptRunStatus::Running => StageStatus::Running,
        ScriptRunStatus::Succeeded => StageStatus::Succeeded,
        ScriptRunStatus::Stopped => StageStatus::Cancelled,
        ScriptRunStatus::Failed | ScriptRunStatus::TimedOut | ScriptRunStatus::Unknown => {
            StageStatus::Failed
        }
    }
}

pub fn load_setup(
    conn: &Connection,
    meta: EnvironmentMeta,
    conversation: ConversationId,
) -> Result<WorktreeSetup, OpError> {
    let run = latest_runs(conn, conversation)?
        .into_iter()
        .find(|run| run.name == SETUP_SCRIPT);
    let script = SetupStep {
        stage: SetupStage::Script,
        status: run.as_ref().map_or(StageStatus::Skipped, script_status),
        detail: run.as_ref().map(|run| run.status.as_str().to_owned()),
    };

    Ok(WorktreeSetup {
        environment_id: meta.environment_id,
        conversation_id: conversation,
        steps: vec![copy_step(conn, conversation)?, script],
        run_id: run.map(|run| run.run_id),
    })
}
