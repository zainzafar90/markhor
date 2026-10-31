use std::sync::Arc;

use axum::extract::rejection::JsonRejection;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::{Extension, Json};
use markhor_contract::ids::{ConversationId, ProjectId, ScriptRunId};
use markhor_contract::project_script::{
    ProjectScript, ProjectScripts, ScriptRunList, ScriptRunReply, SetProjectScripts, StartScriptRun,
};

use crate::access::auth::DeviceOwner;
use crate::http::device_guard::owner_only;
use crate::http::error::ApiError;
use crate::http::write_routes::{Reply, created_or_replayed, parse_id};
use crate::op_error::OpError;
use crate::scripts::project::{project_scripts, set_project_scripts};
use crate::scripts::start::{Started, start_run, stop_run};
use crate::scripts::store::latest_runs;
use crate::server_app::App;

fn scripts_reply(
    app: &App,
    project_id: ProjectId,
    result: Result<Vec<ProjectScript>, OpError>,
) -> Result<Json<ProjectScripts>, ApiError> {
    let env = app.environment_id();
    let scripts = result.map_err(|error| ApiError::from_op(env, error))?;

    Ok(Json(ProjectScripts {
        environment_id: env,
        project_id,
        scripts,
    }))
}

fn run_reply(app: &App, what: &str, result: Result<Started, OpError>) -> Reply<ScriptRunReply> {
    let env = app.environment_id();

    match &result {
        Ok(started) => tracing::info!(
            run_id = %started.run.run_id,
            name = %started.run.name,
            replayed = started.replayed,
            "script {what}"
        ),
        Err(error) => tracing::info!(code = ?error.code(), "script {what} refused"),
    }

    let started = result.map_err(|error| ApiError::from_op(env, error))?;
    let status = match what {
        "start" => created_or_replayed(started.replayed),
        _ => StatusCode::OK,
    };

    Ok((
        status,
        Json(ScriptRunReply {
            environment_id: env,
            replayed: started.replayed,
            run: started.run,
        }),
    ))
}

pub async fn get_project_scripts(
    State(app): State<Arc<App>>,
    Path(project_id): Path<String>,
) -> Result<Json<ProjectScripts>, ApiError> {
    let project_id = ProjectId(parse_id(app.environment_id(), &project_id)?);
    let result = project_scripts(&app.store, project_id).await;

    scripts_reply(&app, project_id, result)
}

/* scripts run as the server user, so only an owner may change them */
pub async fn post_project_scripts(
    State(app): State<Arc<App>>,
    Extension(asker): Extension<DeviceOwner>,
    Path(project_id): Path<String>,
    body: Result<Json<SetProjectScripts>, JsonRejection>,
) -> Result<Json<ProjectScripts>, ApiError> {
    if !asker.is_owner {
        return Err(owner_only(&app, &asker, "project scripts"));
    }

    let env = app.environment_id();
    let project_id = ProjectId(parse_id(env, &project_id)?);
    let Json(body) = body.map_err(|error| ApiError::invalid(env, error.body_text()))?;
    let result = set_project_scripts(&app.store, project_id, body).await;

    if let Ok(scripts) = &result {
        tracing::info!(%project_id, count = scripts.len(), "project scripts saved");
    }

    scripts_reply(&app, project_id, result)
}

pub async fn get_script_runs(
    State(app): State<Arc<App>>,
    Path(conversation_id): Path<String>,
) -> Result<Json<ScriptRunList>, ApiError> {
    let env = app.environment_id();
    let conversation = ConversationId(parse_id(env, &conversation_id)?);
    let runs = app
        .store
        .read(move |conn| latest_runs(conn, conversation))
        .await
        .map_err(|error| ApiError::from_op(env, error))?;

    Ok(Json(ScriptRunList {
        environment_id: env,
        runs,
    }))
}

pub async fn post_script_run(
    State(app): State<Arc<App>>,
    Path(conversation_id): Path<String>,
    body: Result<Json<StartScriptRun>, JsonRejection>,
) -> Reply<ScriptRunReply> {
    let env = app.environment_id();
    let conversation = ConversationId(parse_id(env, &conversation_id)?);
    let Json(body) = body.map_err(|error| ApiError::invalid(env, error.body_text()))?;
    let result = start_run(
        &app.store,
        &app.scripts,
        &app.folder_locks,
        conversation,
        body,
    )
    .await;

    run_reply(&app, "start", result)
}

pub async fn post_script_stop(
    State(app): State<Arc<App>>,
    Path(run_id): Path<String>,
) -> Reply<ScriptRunReply> {
    let run_id = ScriptRunId(parse_id(app.environment_id(), &run_id)?);
    let result = stop_run(&app.store, &app.scripts, run_id).await;

    run_reply(&app, "stop", result)
}
