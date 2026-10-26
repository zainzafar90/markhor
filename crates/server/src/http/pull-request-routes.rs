use std::sync::Arc;

use axum::extract::rejection::QueryRejection;
use axum::extract::{Path, Query, State};
use axum::routing::get;
use axum::{Json, Router};
use zenro_contract::ids::ProjectId;
use zenro_contract::pull_request_detail::{PrChecks, PrDetail, PrPatchReply};
use zenro_contract::pull_request_facts::PrSection;
use zenro_contract::pull_request_list::PrList;
use zenro_contract::reply::ErrorCode;

use crate::http::error::ApiError;
use crate::http::pull_request_route_input::{
    PATH_CAP, PatchParams, ReadParams, failure_error, number_of, project_scope, query,
};
use crate::http::write_routes::parse_id;
use crate::pull_request::event::announce;
use crate::pull_request::json::valid_oid;
use crate::pull_request::list_read::read_list;
use crate::pull_request::read::{Reader, section};
use crate::pull_request::read_diff::PatchRead;
use crate::server_app::App;

pub async fn get_pr_list(
    State(app): State<Arc<App>>,
    Path(project_id): Path<String>,
    params: Result<Query<ReadParams>, QueryRejection>,
) -> Result<Json<PrList>, ApiError> {
    let env = app.environment_id();
    let params = query(env, params)?;
    let cursor = match params.cursor.as_deref() {
        None | Some("") => 0,
        Some(text) => text
            .parse::<usize>()
            .map_err(|_| ApiError::invalid(env, "cursor must be a number"))?,
    };
    let project = project_scope(&app, env, &project_id).await?;
    let read = read_list(project.scope(), &app.pull_requests, cursor, params.force())
        .await
        .map_err(|failure| failure_error(env, failure))?;

    Ok(Json(PrList {
        environment_id: env,
        project_id: ProjectId(parse_id(env, &project_id)?),
        repo: read.repo.clone(),
        rows: read.rows.clone(),
        next_cursor: read.next_cursor.clone(),
    }))
}

pub async fn get_pr_detail(
    State(app): State<Arc<App>>,
    Path((project_id, number)): Path<(String, String)>,
    params: Result<Query<ReadParams>, QueryRejection>,
) -> Result<Json<PrDetail>, ApiError> {
    let env = app.environment_id();
    let params = query(env, params)?;
    let number = number_of(env, &number)?;
    let project = project_scope(&app, env, &project_id).await?;
    let reader = Reader {
        scope: project.scope(),
        caches: &app.pull_requests,
        force: params.force(),
    };
    let read = reader
        .detail(number)
        .await
        .map_err(|failure| failure_error(env, failure))?;

    if params.force() {
        let head = Some(read.header.head_sha.clone());

        announce(&app.store, read.header.repo.clone(), number, head).await;
    }

    Ok(Json(PrDetail {
        environment_id: env,
        header: read.header,
        checks: read.checks,
        conversation: read.conversation,
        files: read.files,
    }))
}

pub async fn get_pr_checks(
    State(app): State<Arc<App>>,
    Path((project_id, number)): Path<(String, String)>,
    params: Result<Query<ReadParams>, QueryRejection>,
) -> Result<Json<PrSection<PrChecks>>, ApiError> {
    let env = app.environment_id();
    let params = query(env, params)?;
    let number = number_of(env, &number)?;
    let project = project_scope(&app, env, &project_id).await?;
    let reader = Reader {
        scope: project.scope(),
        caches: &app.pull_requests,
        force: params.force(),
    };
    let read = reader
        .checks(number, params.force())
        .await
        .map(|read| read.checks.clone());

    Ok(Json(section(read)))
}

pub async fn get_pr_patch(
    State(app): State<Arc<App>>,
    Path((project_id, number)): Path<(String, String)>,
    params: Result<Query<PatchParams>, QueryRejection>,
) -> Result<Json<PrPatchReply>, ApiError> {
    let env = app.environment_id();
    let params = query(env, params)?;
    let number = number_of(env, &number)?;

    if params.path.is_empty() || params.path.len() > PATH_CAP || params.path.contains('\0') {
        return Err(ApiError::invalid(env, "path is not a file path"));
    }

    if !valid_oid(&params.head) {
        return Err(ApiError::invalid(env, "head must be a full commit id"));
    }

    let project = project_scope(&app, env, &project_id).await?;
    let reader = Reader {
        scope: project.scope(),
        caches: &app.pull_requests,
        force: false,
    };
    let read = reader
        .patch(number, &params.path, &params.head)
        .await
        .map_err(|failure| failure_error(env, failure))?;

    match read {
        PatchRead::Found { patch, repo } => Ok(Json(PrPatchReply {
            environment_id: env,
            repo,
            number,
            head_sha: params.head,
            path: params.path,
            patch,
        })),
        PatchRead::HeadMoved => Err(ApiError::new(
            Some(env),
            ErrorCode::PrHeadMoved,
            "The pull request has new commits since you looked. Refresh and check it again.",
        )),
        PatchRead::NoFile => Err(ApiError::new(
            Some(env),
            ErrorCode::NotFound,
            "that file is not in this pull request at this head",
        )),
    }
}

pub fn pull_request_router() -> Router<Arc<App>> {
    Router::new()
        .route("/projects/{project_id}/prs", get(get_pr_list))
        .route("/projects/{project_id}/prs/{number}", get(get_pr_detail))
        .route(
            "/projects/{project_id}/prs/{number}/checks",
            get(get_pr_checks),
        )
        .route(
            "/projects/{project_id}/prs/{number}/patch",
            get(get_pr_patch),
        )
}
