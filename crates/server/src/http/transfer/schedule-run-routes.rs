use std::sync::Arc;

use axum::extract::rejection::JsonRejection;
use axum::extract::{Path, Query, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use markhor_contract::ids::ConversationId;
use markhor_contract::schedule_run::{ScheduleRunList, ScheduleRunReply};
use markhor_contract::schedule_task::{
    MAX_RUNS_KEPT, ResumeAtReset, ResumeOfferReply, ScheduleTaskReply,
};
use serde::Deserialize;
use uuid::Uuid;

use crate::http::error::ApiError;
use crate::http::query_number::empty_as_none;
use crate::http::schedule_routes::{body_of, now, task_id};
use crate::http::write_routes::{Reply, created_or_replayed, parse_id};
use crate::op_error::OpError;
use crate::schedule::reads::list_runs_view;
use crate::schedule::resume::{create_resume, offer_for};
use crate::schedule::run_now::claim_then_launch;
use crate::schedule::run_row::run_view;
use crate::schedule::timer::launch;
use crate::server_app::App;

const DEFAULT_RUNS: u32 = 100;

/* one id per click, kept across its retries; absent: a tab from before this release */
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RunNowBody {
    operation_id: Option<Uuid>,
}

fn outdated_tab() -> OpError {
    OpError::invalid("Markhor was updated. Reload this page, then run the task again.")
}

async fn post_run_now(
    State(app): State<Arc<App>>,
    Path(id): Path<String>,
    body: Result<Json<RunNowBody>, JsonRejection>,
) -> Reply<ScheduleRunReply> {
    let env = app.environment_id();
    let (id, body) = (task_id(&app, &id)?, body_of(&app, body)?);
    let operation = body
        .operation_id
        .ok_or_else(|| ApiError::from_op(env, outdated_tab()))?;
    let at = now(&app)?;
    let launcher = app.clone();
    let claim = claim_then_launch(&app.store, id, at, operation, move |claim| {
        launch(&launcher, claim.clone());
    })
    .await
    .map_err(|error| ApiError::from_op(env, error))?;
    let run = run_view(&claim.run).map_err(|error| ApiError::from_op(env, error))?;
    let status = created_or_replayed(claim.replayed);

    tracing::info!(task_id = %id, "schedule task run now");

    Ok((
        status,
        Json(ScheduleRunReply {
            environment_id: env,
            run,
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

pub fn run_router() -> Router<Arc<App>> {
    Router::new()
        .route("/schedule/tasks/{id}/run-now", post(post_run_now))
        .route("/schedule/tasks/{id}/runs", get(get_runs))
        .route(
            "/conversations/{id}/schedule/resume",
            get(get_resume).post(post_resume),
        )
}
