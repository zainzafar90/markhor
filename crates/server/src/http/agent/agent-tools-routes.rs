use std::sync::Arc;

use axum::Extension;
use axum::extract::rejection::JsonRejection;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::get;
use axum::{Json, Router};
use markhor_contract::agent_mcp::{ProjectAgentTools, ProjectAgentToolsReply};
use markhor_contract::ids::ProjectId;

use crate::access::auth::DeviceOwner;
use crate::http::error::ApiError;
use crate::http::write_routes::{Reply, parse_id};
use crate::mcp::project_setting::{is_enabled, set_enabled};
use crate::server_app::App;

fn reply(app: &App, project_id: ProjectId, enabled: bool) -> ProjectAgentToolsReply {
    ProjectAgentToolsReply {
        environment_id: app.environment_id(),
        project_id,
        enabled,
    }
}

async fn get_agent_tools(
    State(app): State<Arc<App>>,
    Path(id): Path<String>,
) -> Result<Json<ProjectAgentToolsReply>, ApiError> {
    let env = app.environment_id();
    let project_id = ProjectId(parse_id(env, &id)?);
    let enabled = app
        .store
        .read(move |conn| is_enabled(conn, project_id))
        .await
        .map_err(|error| ApiError::from_op(env, error))?;

    Ok(Json(reply(&app, project_id, enabled)))
}

async fn post_agent_tools(
    State(app): State<Arc<App>>,
    Extension(asker): Extension<DeviceOwner>,
    Path(id): Path<String>,
    body: Result<Json<ProjectAgentTools>, JsonRejection>,
) -> Reply<ProjectAgentToolsReply> {
    let env = app.environment_id();
    let project_id = ProjectId(parse_id(env, &id)?);
    let Json(setting) = body.map_err(|error| ApiError::invalid(env, error.body_text()))?;

    set_enabled(
        &app.store,
        &app.mcp,
        project_id,
        setting.enabled,
        asker.label(),
    )
    .await
    .map_err(|error| ApiError::from_op(env, error))?;
    tracing::info!(%project_id, enabled = setting.enabled, "agent tools setting changed");

    Ok((
        StatusCode::OK,
        Json(reply(&app, project_id, setting.enabled)),
    ))
}

pub fn agent_tools_router() -> Router<Arc<App>> {
    Router::new().route(
        "/projects/{project_id}/agent-tools",
        get(get_agent_tools).post(post_agent_tools),
    )
}
