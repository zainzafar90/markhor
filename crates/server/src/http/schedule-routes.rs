use std::sync::Arc;

use axum::extract::rejection::JsonRejection;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Deserialize;
use zenro_contract::ids::{ConversationId, ScheduleTaskId};
use zenro_contract::schedule_run::{ScheduleRunList, ScheduleRunReply};
use zenro_contract::schedule_task::{
    CreateScheduleTask, MAX_RUNS_KEPT, ResumeAtReset, ResumeOfferReply, ScheduleCreator,
    ScheduleTaskList, ScheduleTaskReply, SetScheduleEnabled, UpdateScheduleTask,
};
use zenro_contract::write::OkReply;

use crate::http::error::ApiError;
use crate::http::query_number::empty_as_none;
use crate::http::write_routes::{Reply, ResumeBody, created_or_replayed, parse_id};
use crate::op_error::OpError;
use crate::schedule::claim::claim_manual;
use crate::schedule::ops::{create_task, delete_task, set_enabled, update_task};
use crate::schedule::reads::{list_runs_view, list_tasks_view};
use crate::schedule::resume::{create_resume, offer_for};
use crate::schedule::run_row::run_view;
use crate::schedule::timer::launch;
use crate::server_app::App;

const DEFAULT_RUNS: u32 = 100;

fn now(app: &App) -> Result<i64, ApiError> {
    app.barriers
        .clock()
        .now_unix()
        .map_err(|error| ApiError::from_op(app.environment_id(), OpError::Persistence(error)))
}

fn task_id(app: &App, text: &str) -> Result<ScheduleTaskId, ApiError> {
    Ok(ScheduleTaskId(parse_id(app.environment_id(), text)?))
}

fn body_of<T>(app: &App, body: Result<Json<T>, JsonRejection>) -> Result<T, ApiError> {
    let Json(body) =
        body.map_err(|error| ApiError::invalid(app.environment_id(), error.body_text()))?;

    Ok(body)
}

async fn get_tasks(State(app): State<Arc<App>>) -> Result<Json<ScheduleTaskList>, ApiError> {
    let env = app.environment_id();
    let tasks = list_tasks_view(&app.store)
        .await
        .map_err(|error| ApiError::from_op(env, error))?;

    Ok(Json(ScheduleTaskList {
        environment_id: env,
        tasks,
    }))
}

async fn post_task(
    State(app): State<Arc<App>>,
    body: Result<Json<CreateScheduleTask>, JsonRejection>,
) -> Reply<ScheduleTaskReply> {
    let env = app.environment_id();
    let body = body_of(&app, body)?;
    let created = create_task(
        &app.store,
        app.submit.adapters.clone(),
        body,
        ScheduleCreator::Person,
        now(&app)?,
    )
    .await;
    let (task, replayed) = created.map_err(|error| ApiError::from_op(env, error))?;

    app.schedule_wake.notify_one();

    Ok((
        created_or_replayed(replayed),
        Json(ScheduleTaskReply {
            environment_id: env,
            replayed,
            task,
        }),
    ))
}

async fn post_update(
    State(app): State<Arc<App>>,
    Path(id): Path<String>,
    body: Result<Json<UpdateScheduleTask>, JsonRejection>,
) -> Reply<ScheduleTaskReply> {
    let env = app.environment_id();
    let (id, body) = (task_id(&app, &id)?, body_of(&app, body)?);
    let adapters = app.submit.adapters.clone();
    let task = update_task(&app.store, adapters, id, body, now(&app)?)
        .await
        .map_err(|error| ApiError::from_op(env, error))?;

    app.schedule_wake.notify_one();

    Ok(reply(&app, task))
}

async fn post_enabled(
    State(app): State<Arc<App>>,
    Path(id): Path<String>,
    body: Result<Json<SetScheduleEnabled>, JsonRejection>,
) -> Reply<ScheduleTaskReply> {
    let env = app.environment_id();
    let (id, body) = (task_id(&app, &id)?, body_of(&app, body)?);
    let task = set_enabled(&app.store, id, body, now(&app)?)
        .await
        .map_err(|error| ApiError::from_op(env, error))?;

    app.schedule_wake.notify_one();
    tracing::info!(task_id = %id, enabled = task.enabled, "schedule task switched");

    Ok(reply(&app, task))
}

fn reply(
    app: &App,
    task: zenro_contract::schedule_task::ScheduleTaskView,
) -> (StatusCode, Json<ScheduleTaskReply>) {
    (
        StatusCode::OK,
        Json(ScheduleTaskReply {
            environment_id: app.environment_id(),
            replayed: false,
            task,
        }),
    )
}

async fn post_run_now(
    State(app): State<Arc<App>>,
    Path(id): Path<String>,
    body: Result<Json<ResumeBody>, JsonRejection>,
) -> Reply<ScheduleRunReply> {
    let env = app.environment_id();
    let (id, _) = (task_id(&app, &id)?, body_of(&app, body)?);
    let at = now(&app)?;
    let claim = app
        .store
        .write(move |tx| claim_manual(tx, id, at))
        .await
        .map_err(|error| ApiError::from_op(env, error))?;
    let run = run_view(&claim.run).map_err(|error| ApiError::from_op(env, error))?;
    let status = created_or_replayed(claim.replayed);

    launch(&app, claim);
    tracing::info!(task_id = %id, "schedule task run now");

    Ok((
        status,
        Json(ScheduleRunReply {
            environment_id: env,
            run,
        }),
    ))
}

async fn post_delete(
    State(app): State<Arc<App>>,
    Path(id): Path<String>,
    body: Result<Json<ResumeBody>, JsonRejection>,
) -> Reply<OkReply> {
    let (id, _) = (task_id(&app, &id)?, body_of(&app, body)?);

    delete_task(&app.store, id)
        .await
        .map_err(|error| ApiError::from_op(app.environment_id(), error))?;
    app.schedule_wake.notify_one();

    Ok((
        StatusCode::OK,
        Json(OkReply {
            environment_id: app.environment_id(),
        }),
    ))
}

#[derive(Debug, Deserialize)]
struct RunsQuery {
    #[serde(default, deserialize_with = "empty_as_none")]
    limit: Option<u32>,
}

async fn get_runs(
    State(app): State<Arc<App>>,
    Path(id): Path<String>,
    Query(query): Query<RunsQuery>,
) -> Result<Json<ScheduleRunList>, ApiError> {
    let env = app.environment_id();
    let id = task_id(&app, &id)?;
    let limit = query.limit.unwrap_or(DEFAULT_RUNS).clamp(1, MAX_RUNS_KEPT);
    let runs = list_runs_view(&app.store, id, limit)
        .await
        .map_err(|error| ApiError::from_op(env, error))?;

    Ok(Json(ScheduleRunList {
        environment_id: env,
        task_id: id,
        runs,
    }))
}

async fn get_resume(
    State(app): State<Arc<App>>,
    Path(id): Path<String>,
) -> Result<Json<ResumeOfferReply>, ApiError> {
    let env = app.environment_id();
    let chat = ConversationId(parse_id(env, &id)?);
    let at = now(&app)?;
    let offer = app
        .store
        .read(move |conn| offer_for(conn, chat, at))
        .await
        .map_err(|error| ApiError::from_op(env, error))?;

    Ok(Json(ResumeOfferReply {
        environment_id: env,
        offer,
    }))
}

async fn post_resume(
    State(app): State<Arc<App>>,
    Path(id): Path<String>,
    body: Result<Json<ResumeAtReset>, JsonRejection>,
) -> Reply<ScheduleTaskReply> {
    let env = app.environment_id();
    let chat = ConversationId(parse_id(env, &id)?);
    let body = body_of(&app, body)?;
    let adapters = app.submit.adapters.clone();
    let made = create_resume(&app.store, adapters, chat, body, now(&app)?).await;
    let (task, replayed) = made.map_err(|error| ApiError::from_op(env, error))?;

    app.schedule_wake.notify_one();

    Ok((
        created_or_replayed(replayed),
        Json(ScheduleTaskReply {
            environment_id: env,
            replayed,
            task,
        }),
    ))
}

pub fn schedule_router() -> Router<Arc<App>> {
    Router::new()
        .route("/schedule/tasks", get(get_tasks).post(post_task))
        .route("/schedule/tasks/{id}/update", post(post_update))
        .route("/schedule/tasks/{id}/enabled", post(post_enabled))
        .route("/schedule/tasks/{id}/run-now", post(post_run_now))
        .route("/schedule/tasks/{id}/delete", post(post_delete))
        .route("/schedule/tasks/{id}/runs", get(get_runs))
        .route(
            "/conversations/{id}/schedule/resume",
            get(get_resume).post(post_resume),
        )
}
