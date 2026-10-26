use std::sync::Arc;

use axum::extract::rejection::JsonRejection;
use axum::extract::{Path, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Deserialize;
use zenro_contract::ids::EnvironmentId;
use zenro_contract::pull_request_draft::{PrDraftBody, PrDraftKind, PrDraftList};
use zenro_contract::pull_request_facts::PrFailure;
use zenro_contract::pull_request_write::{PrWriteReply, PrWriteRequest};

use crate::http::error::ApiError;
use crate::http::pull_request_route_input::{
    ProjectScope, failure_error, number_of, project_scope,
};
use crate::pull_request::write::{Writer, write_pr};
use crate::pull_request::write_drafts::{discard_draft, list_drafts, put_draft};
use crate::pull_request::write_stop::{WriteStop, write_message};
use crate::server_app::App;

/* the draft to drop: kind, and the thread for a reply */
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DraftKey {
    pub kind: PrDraftKind,
    pub thread_id: Option<String>,
}

fn stop_error(env: EnvironmentId, stop: WriteStop) -> ApiError {
    match stop {
        WriteStop::Refused(error) => ApiError::from_op(env, error),
        WriteStop::Gh(failure) => gh_error(env, failure),
    }
}

fn gh_error(env: EnvironmentId, failure: PrFailure) -> ApiError {
    let class = failure.class;
    let mut error = failure_error(env, failure);

    if let Some(text) = write_message(class) {
        error.message = text.to_owned();
    }

    error
}

/* the key is the remote's repo, so no gh call is needed */
async fn draft_list(
    app: &App,
    project: &ProjectScope,
    number: u64,
) -> Result<PrDraftList, ApiError> {
    let env = app.environment_id();
    let drafts = list_drafts(&app.store, &project.repo, number)
        .await
        .map_err(|error| ApiError::from_op(env, error))?;

    Ok(PrDraftList {
        environment_id: env,
        repo: project.repo.clone(),
        number,
        drafts,
    })
}

async fn target(
    app: &App,
    project_id: &str,
    number: &str,
) -> Result<(ProjectScope, u64), ApiError> {
    let env = app.environment_id();
    let number = number_of(env, number)?;

    Ok((project_scope(app, env, project_id).await?, number))
}

pub async fn get_pr_drafts(
    State(app): State<Arc<App>>,
    Path((project_id, number)): Path<(String, String)>,
) -> Result<Json<PrDraftList>, ApiError> {
    let (project, number) = target(&app, &project_id, &number).await?;

    Ok(Json(draft_list(&app, &project, number).await?))
}

pub async fn put_pr_draft(
    State(app): State<Arc<App>>,
    Path((project_id, number)): Path<(String, String)>,
    body: Result<Json<PrDraftBody>, JsonRejection>,
) -> Result<Json<PrDraftList>, ApiError> {
    let env = app.environment_id();
    let Json(body) = body.map_err(|error| ApiError::invalid(env, error.body_text()))?;
    let (project, number) = target(&app, &project_id, &number).await?;

    put_draft(&app.store, &project.repo, number, body)
        .await
        .map_err(|error| ApiError::from_op(env, error))?;

    Ok(Json(draft_list(&app, &project, number).await?))
}

pub async fn post_pr_draft_discard(
    State(app): State<Arc<App>>,
    Path((project_id, number)): Path<(String, String)>,
    body: Result<Json<DraftKey>, JsonRejection>,
) -> Result<Json<PrDraftList>, ApiError> {
    let env = app.environment_id();
    let Json(key) = body.map_err(|error| ApiError::invalid(env, error.body_text()))?;
    let (project, number) = target(&app, &project_id, &number).await?;

    discard_draft(
        &app.store,
        &project.repo,
        number,
        key.kind,
        key.thread_id.as_deref(),
    )
    .await
    .map_err(|error| ApiError::from_op(env, error))?;

    Ok(Json(draft_list(&app, &project, number).await?))
}

pub async fn post_pr_write(
    State(app): State<Arc<App>>,
    Path(project_id): Path<String>,
    body: Result<Json<PrWriteRequest>, JsonRejection>,
) -> Result<Json<PrWriteReply>, ApiError> {
    let env = app.environment_id();
    let Json(request) = body.map_err(|error| ApiError::invalid(env, error.body_text()))?;
    let number = request.number;

    if number == 0 {
        return Err(ApiError::invalid(
            env,
            "the pull request number must be positive",
        ));
    }

    let project = project_scope(&app, env, &project_id).await?;
    let writer = Writer {
        scope: project.scope(),
        caches: &app.pull_requests,
        store: &app.store,
        env,
    };
    let result = write_pr(&writer, &request).await;

    match &result {
        Ok(_) => tracing::info!(number, "pr write done"),
        Err(WriteStop::Refused(error)) => {
            tracing::info!(number, code = ?error.code(), "pr write refused");
        }
        Err(WriteStop::Gh(failure)) => {
            tracing::warn!(number, class = ?failure.class, "pr write stopped");
        }
    }

    result.map(Json).map_err(|stop| stop_error(env, stop))
}

pub fn pull_request_write_router() -> Router<Arc<App>> {
    Router::new()
        .route("/projects/{project_id}/prs/write", post(post_pr_write))
        .route(
            "/projects/{project_id}/prs/{number}/drafts",
            get(get_pr_drafts).put(put_pr_draft),
        )
        .route(
            "/projects/{project_id}/prs/{number}/drafts/discard",
            post(post_pr_draft_discard),
        )
}
