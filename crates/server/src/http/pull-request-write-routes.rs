use std::path::Path as FsPath;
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
use crate::http::pull_request_route_input::{failure_error, number_of, project_dir};
use crate::pull_request::read::Reader;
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

/* the repo name is the key, so it comes from the PR itself */
async fn draft_list(app: &App, dir: &FsPath, number: u64) -> Result<PrDraftList, ApiError> {
    let env = app.environment_id();
    let reader = Reader {
        dir,
        caches: &app.pull_requests,
        force: false,
    };
    let header = reader
        .header(number, false)
        .await
        .map_err(|failure| failure_error(env, failure))?;
    let drafts = list_drafts(&app.store, &header.repo, number)
        .await
        .map_err(|error| ApiError::from_op(env, error))?;

    Ok(PrDraftList {
        environment_id: env,
        repo: header.repo.clone(),
        number,
        drafts,
    })
}

async fn target(
    app: &App,
    project_id: &str,
    number: &str,
) -> Result<(std::path::PathBuf, u64), ApiError> {
    let env = app.environment_id();
    let number = number_of(env, number)?;

    Ok((project_dir(app, env, project_id).await?, number))
}

pub async fn get_pr_drafts(
    State(app): State<Arc<App>>,
    Path((project_id, number)): Path<(String, String)>,
) -> Result<Json<PrDraftList>, ApiError> {
    let (dir, number) = target(&app, &project_id, &number).await?;

    Ok(Json(draft_list(&app, &dir, number).await?))
}

pub async fn put_pr_draft(
    State(app): State<Arc<App>>,
    Path((project_id, number)): Path<(String, String)>,
    body: Result<Json<PrDraftBody>, JsonRejection>,
) -> Result<Json<PrDraftList>, ApiError> {
    let env = app.environment_id();
    let Json(body) = body.map_err(|error| ApiError::invalid(env, error.body_text()))?;
    let (dir, number) = target(&app, &project_id, &number).await?;
    let list = draft_list(&app, &dir, number).await?;

    put_draft(&app.store, &list.repo, number, body)
        .await
        .map_err(|error| ApiError::from_op(env, error))?;

    Ok(Json(draft_list(&app, &dir, number).await?))
}

pub async fn post_pr_draft_discard(
    State(app): State<Arc<App>>,
    Path((project_id, number)): Path<(String, String)>,
    body: Result<Json<DraftKey>, JsonRejection>,
) -> Result<Json<PrDraftList>, ApiError> {
    let env = app.environment_id();
    let Json(key) = body.map_err(|error| ApiError::invalid(env, error.body_text()))?;
    let (dir, number) = target(&app, &project_id, &number).await?;
    let list = draft_list(&app, &dir, number).await?;

    discard_draft(
        &app.store,
        &list.repo,
        number,
        key.kind,
        key.thread_id.as_deref(),
    )
    .await
    .map_err(|error| ApiError::from_op(env, error))?;

    Ok(Json(draft_list(&app, &dir, number).await?))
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

    let dir = project_dir(&app, env, &project_id).await?;
    let writer = Writer {
        dir: &dir,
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
