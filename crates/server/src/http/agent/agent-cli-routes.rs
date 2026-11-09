use std::sync::Arc;

use axum::extract::rejection::QueryRejection;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::routing::get;
use axum::{Extension, Json, Router};
use markhor_contract::agent_cli::{AgentCliList, AgentUpdateReply, AgentUpdateView};
use markhor_contract::harness::Harness;
use markhor_contract::reply::ErrorCode;
use serde::Deserialize;

use crate::access::auth::DeviceOwner;
use crate::agent_cli::spec::spec_of;
use crate::http::error::ApiError;
use crate::http::write_routes::Reply;
use crate::server_app::App;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AgentsQuery {
    #[serde(default)]
    pub refresh: bool,
    /* npm lookup only for the Agents card */
    #[serde(default)]
    pub latest: bool,
}

fn managed(app: &App, text: &str) -> Result<Harness, ApiError> {
    let missing = || {
        ApiError::new(
            Some(app.environment_id()),
            ErrorCode::NotFound,
            "no such agent",
        )
    };
    let harness: Harness = serde_json::from_value(serde_json::Value::String(text.to_owned()))
        .map_err(|_| missing())?;

    spec_of(harness)
        .map(|spec| spec.harness)
        .ok_or_else(missing)
}

async fn get_agents(
    State(app): State<Arc<App>>,
    query: Result<Query<AgentsQuery>, QueryRejection>,
) -> Result<Json<AgentCliList>, ApiError> {
    let env = app.environment_id();
    let Query(query) = query.map_err(|error| ApiError::invalid(env, error.body_text()))?;
    let listed = if query.latest {
        app.agent_cli.list_with_latest(query.refresh).await
    } else {
        app.agent_cli.list(query.refresh).await
    };
    let agents = listed.map_err(|error| ApiError::from_op(env, error))?;

    Ok(Json(AgentCliList {
        environment_id: env,
        agents,
    }))
}

async fn get_update(
    State(app): State<Arc<App>>,
    Path(harness): Path<String>,
) -> Result<Json<AgentUpdateView>, ApiError> {
    let harness = managed(&app, &harness)?;

    let env = app.environment_id();
    let update = app
        .agent_cli
        .update_view(harness)
        .await
        .map_err(|error| ApiError::from_op(env, error))?;

    match update {
        Some(update) => Ok(Json(update)),
        None => Err(ApiError::new(
            Some(env),
            ErrorCode::NotFound,
            "no update has run since the server started",
        )),
    }
}

async fn post_update(
    State(app): State<Arc<App>>,
    Extension(asker): Extension<DeviceOwner>,
    Path(harness): Path<String>,
) -> Reply<AgentUpdateReply> {
    let env = app.environment_id();

    if !asker.is_owner {
        tracing::warn!(by = asker.label(), "agent update refused: not an owner");

        return Err(ApiError::new(
            Some(env),
            ErrorCode::OwnerOnly,
            "only an owner device may update an agent",
        ));
    }

    let harness = managed(&app, &harness)?;
    let started = app
        .agent_cli
        .start_update(harness)
        .await
        .inspect_err(|error| {
            tracing::warn!(harness = harness.as_str(), code = ?error.code(), "agent update refused");
        })
        .map_err(|error| ApiError::from_op(env, error))?;
    let status = match started.replayed {
        true => StatusCode::OK,
        false => StatusCode::ACCEPTED,
    };

    Ok((
        status,
        Json(AgentUpdateReply {
            environment_id: env,
            replayed: started.replayed,
            update: started.update,
        }),
    ))
}

pub fn agent_cli_router() -> Router<Arc<App>> {
    Router::new().route("/agents", get(get_agents)).route(
        "/agents/{harness}/update",
        get(get_update).post(post_update),
    )
}
