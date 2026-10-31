use std::sync::Arc;

use axum::extract::rejection::JsonRejection;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Json, Router};
use markhor_contract::ids::ScheduleTaskId;
use markhor_contract::schedule_task::{
    CreateScheduleTask, ScheduleCreator, ScheduleTaskList, ScheduleTaskReply, SetScheduleEnabled,
    UpdateScheduleTask,
};
use markhor_contract::write::OkReply;

use crate::http::error::ApiError;
use crate::http::schedule_run_routes::run_router;
use crate::http::write_routes::{Reply, ResumeBody, created_or_replayed, parse_id};
use crate::op_error::OpError;
use crate::schedule::edit::{delete_task, set_enabled, update_task};
use crate::schedule::ops::create_task;
use crate::schedule::reads::list_tasks_view;
use crate::server_app::App;

pub fn now(app: &App) -> Result<i64, ApiError> {
    app.barriers
        .clock()
        .now_unix()
        .map_err(|error| ApiError::from_op(app.environment_id(), OpError::Persistence(error)))
}

pub fn task_id(app: &App, text: &str) -> Result<ScheduleTaskId, ApiError> {
    Ok(ScheduleTaskId(parse_id(app.environment_id(), text)?))
}

pub fn body_of<T>(app: &App, body: Result<Json<T>, JsonRejection>) -> Result<T, ApiError> {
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
    task: markhor_contract::schedule_task::ScheduleTaskView,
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

pub fn schedule_router() -> Router<Arc<App>> {
    Router::new()
        .merge(run_router())
        .route("/schedule/tasks", get(get_tasks).post(post_task))
        .route("/schedule/tasks/{id}/update", post(post_update))
        .route("/schedule/tasks/{id}/enabled", post(post_enabled))
        .route("/schedule/tasks/{id}/remove", post(post_delete))
}
