use std::sync::Arc;

use axum::Json;
use axum::extract::{Path, State};
use markhor_contract::pull_request_team::PrTeamList;

use crate::http::error::ApiError;
use crate::http::pull_request_route_input::{failure_error, project_scope};
use crate::pull_request::deadline::within;
use crate::pull_request::gh::GH_DEADLINE;
use crate::pull_request::teams::{org_of, read_teams};
use crate::server_app::App;

/* read when the picker opens; never cached */
pub async fn get_pr_teams(
    State(app): State<Arc<App>>,
    Path(project_id): Path<String>,
) -> Result<Json<PrTeamList>, ApiError> {
    let env = app.environment_id();
    let project = project_scope(&app, env, &project_id).await?;
    let teams = within(read_teams(project.scope()), GH_DEADLINE)
        .await
        .map_err(|failure| failure_error(env, failure))?;

    Ok(Json(PrTeamList {
        environment_id: env,
        org: org_of(&project.repo).to_owned(),
        teams,
    }))
}
