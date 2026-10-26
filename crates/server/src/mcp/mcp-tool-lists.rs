use rusqlite::Connection;
use serde_json::{Value, json};
use zenro_contract::agent_cli::AgentCliStatus;
use zenro_contract::ids::ProjectId;
use zenro_contract::schedule_plan::ScheduleTarget;

use crate::conversation::status::{STATUS_COLUMNS, StatusColumns, summarize_status};
use crate::mcp::failure::McpResult;
use crate::mcp::sessions::McpScope;
use crate::mcp::tool_output::ToolOutput;
use crate::op_error::OpError;
use crate::schedule::task_row::{all_tasks, task_view};
use crate::server_app::App;

const MAX_CHATS: u32 = 100;
const MAX_MODELS_PER_AGENT: usize = 40;

fn chats_sql() -> String {
    format!(
        "SELECT c.conversation_id, c.title, c.harness,
    {STATUS_COLUMNS},
    c.queue_paused_reason IS NOT NULL,
    (SELECT g.parent_conversation_id FROM agent_creations g
     WHERE g.result_id = c.conversation_id AND g.kind = 'chat')
 FROM conversations c WHERE c.project_id = ?1 AND c.archived_at IS NULL
 ORDER BY c.last_activity_at DESC LIMIT ?2"
    )
}

pub async fn list_chats(app: &App, scope: McpScope) -> McpResult<ToolOutput> {
    let chats = app
        .store
        .read(move |conn| chats_of(conn, scope.project_id))
        .await?;

    Ok(ToolOutput::plain(
        json!({ "chats": chats, "limit": MAX_CHATS }),
    ))
}

fn chats_of(conn: &Connection, project: ProjectId) -> Result<Vec<Value>, OpError> {
    let mut statement = conn.prepare_cached(&chats_sql())?;
    let rows = statement.query_map(rusqlite::params![project.to_string(), MAX_CHATS], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, String>(2)?,
            StatusColumns::read(row, 3)?,
            row.get::<_, bool>(8)?,
            row.get::<_, Option<String>>(9)?,
        ))
    })?;
    let mut chats = Vec::new();

    for row in rows {
        let (id, title, agent, columns, paused, parent) = row?;

        chats.push(json!({
            "chat_id": id,
            "title": title,
            "agent": agent,
            "status": summarize_status(&columns.facts(paused)),
            "started_by": parent
        }));
    }

    Ok(chats)
}

/* ready agents only, with the models their last probe saw */
pub async fn list_agents(app: &App, scope: McpScope) -> McpResult<ToolOutput> {
    let views = app.agent_cli.list(false).await?;
    let ready: Vec<_> = views
        .into_iter()
        .filter(|view| view.enabled && view.status == AgentCliStatus::Ready)
        .collect();
    let entries = ready
        .iter()
        .filter_map(|view| {
            app.submit
                .adapters
                .get(view.harness)
                .map(|adapter| (view.harness, adapter.clone()))
        })
        .collect();
    let project = scope.project_id;
    let cwd = app
        .store
        .read(move |conn| crate::project::row::live_project(conn, project))
        .await?;
    let models = app
        .models
        .list(entries, std::path::Path::new(&cwd.path))
        .await;
    let agents: Vec<Value> = ready
        .iter()
        .map(|view| {
            let listed = models.iter().find(|found| found.harness == view.harness);
            let names: Vec<&str> = listed
                .and_then(|found| found.models.as_ref())
                .map(|found| {
                    found
                        .iter()
                        .take(MAX_MODELS_PER_AGENT)
                        .map(|m| m.id.as_str())
                        .collect()
                })
                .unwrap_or_default();

            json!({ "agent": view.harness, "version": view.version, "models": names })
        })
        .collect();

    Ok(ToolOutput::plain(json!({ "agents": agents })))
}

pub async fn list_scheduled_tasks(app: &App, scope: McpScope) -> McpResult<ToolOutput> {
    let tasks = app
        .store
        .read(move |conn| project_tasks(conn, scope.project_id))
        .await?;

    Ok(ToolOutput::plain(json!({ "tasks": tasks })))
}

fn project_tasks(conn: &Connection, project: ProjectId) -> Result<Vec<Value>, OpError> {
    let mut tasks = Vec::new();

    for row in all_tasks(conn)? {
        let in_project = match &row.target {
            ScheduleTarget::NewChat { project_id, .. } => *project_id == project,
            ScheduleTarget::Chat { conversation_id } => {
                chat_project(conn, conversation_id.to_string())? == Some(project.to_string())
            }
        };

        if !in_project {
            continue;
        }

        let view = task_view(conn, &row)?;

        tasks.push(json!({
            "task_id": view.task_id,
            "name": view.name,
            "schedule": view.schedule,
            "time_zone": view.time_zone,
            "enabled": view.enabled,
            "created_by": view.created_by,
            "paused_reason": view.paused_reason,
            "next_due_at": view.next_due_at
        }));
    }

    Ok(tasks)
}

fn chat_project(conn: &Connection, chat: String) -> Result<Option<String>, OpError> {
    let project = conn.query_row(
        "SELECT project_id FROM conversations WHERE conversation_id = ?1",
        [chat],
        |row| row.get(0),
    );

    match project {
        Ok(project) => Ok(project),
        Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
        Err(error) => Err(error.into()),
    }
}
