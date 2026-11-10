use std::sync::Arc;

use axum::Json;
use axum::extract::rejection::QueryRejection;
use axum::extract::{Path, Query, State};
use markhor_contract::pull_request_detail::PrPatchReply;
use markhor_contract::reply::ErrorCode;

use crate::git::pr_read::valid_oid;
use crate::http::error::ApiError;
use crate::http::input::query_params;
use crate::http::pull_request_gitlab_routes::glab_error;
use crate::http::pull_request_route_input::{
    PatchParams, failure_error, github_scope, number_of, project_remote,
};
use crate::pull_request::gitlab_patch::patch as gitlab_patch;
use crate::pull_request::read::Reader;
use crate::pull_request::read_diff::PatchRead;
use crate::pull_request::repo::Remote;
use crate::pull_request::write_check::PATH_CAP;
use crate::pull_request::write_stop::head_moved;
use crate::server_app::App;

pub async fn get_pr_patch(
    State(app): State<Arc<App>>,
    Path((project_id, number)): Path<(String, String)>,
    params: Result<Query<PatchParams>, QueryRejection>,
) -> Result<Json<PrPatchReply>, ApiError> {
    let env = app.environment_id();
    let params = query_params(env, params)?;
    let number = number_of(env, &number)?;

    if params.path.is_empty() || params.path.len() > PATH_CAP || params.path.contains('\0') {
        return Err(ApiError::invalid(env, "path is not a file path"));
    }

    if !valid_oid(&params.head) {
        return Err(ApiError::invalid(env, "head must be a full commit id"));
    }

    let (id, dir, remote) = project_remote(&app, env, &project_id).await?;
    let read = match &remote {
        Remote::GitLab(project) => gitlab_patch(&dir, project, number, &params.path, &params.head)
            .await
            .map_err(|failure| glab_error(env, failure))?,
        Remote::GitHub(_) => {
            let project = github_scope(env, id, dir, remote)?;
            let reader = Reader {
                scope: project.scope(),
                caches: &app.pull_requests,
            };

            reader
                .patch(number, &params.path, &params.head)
                .await
                .map_err(|failure| failure_error(env, failure))?
        }
    };

    match read {
        PatchRead::Found { patch, repo } => Ok(Json(PrPatchReply {
            environment_id: env,
            repo,
            number,
            head_sha: params.head,
            path: params.path,
            patch,
        })),
        PatchRead::HeadMoved => Err(ApiError::from_op(env, head_moved())),
        PatchRead::NoFile => Err(ApiError::new(
            Some(env),
            ErrorCode::NotFound,
            "that file is not in this pull request at this head",
        )),
    }
}
