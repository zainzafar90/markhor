use std::path::PathBuf;
use std::sync::Arc;

use axum::Json;
use axum::extract::rejection::QueryRejection;
use axum::extract::{Path, Query, State};
use markhor_contract::acp_agent::AcpAgentId;
use markhor_contract::adapter::Adapter;
use markhor_contract::harness::Harness;
use markhor_contract::ids::{ConversationId, ProjectId};
use markhor_contract::model_list::ModelsReply;
use markhor_contract::reply::ErrorCode;
use markhor_contract::usage_limits::LimitsReply;
use markhor_contract::usage_summary::{ChatUsageReply, SummaryRange, UsageSummaryReply};
use serde::Deserialize;

use crate::adapter_select::Adapters;
use crate::http::error::ApiError;
use crate::http::write_routes::parse_id;
use crate::models::catalog::AgentEntry;
use crate::op_error::OpError;
use crate::project::row::live_project;
use crate::server_app::App;
use crate::usage::chat_usage::chat_usage;
use crate::usage::limits_read::read_limits;
use crate::usage::summary::usage_summary;

const HARNESSES: [Harness; 6] = [
    Harness::Claude,
    Harness::Codex,
    Harness::Opencode,
    Harness::Pi,
    Harness::Cursor,
    Harness::Fake,
];

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ModelsQuery {
    #[serde(default)]
    pub harness: Option<String>,
    /* one ACP agent's own list */
    #[serde(default)]
    pub acp_agent: Option<String>,
    /* the chat's project: OpenCode lists per folder */
    #[serde(default)]
    pub project: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SummaryQuery {
    pub range: SummaryRange,
}

/* empty harness means every enabled agent */
fn chosen_agents(adapters: &Adapters, harness: Option<&str>) -> Result<Vec<AgentEntry>, OpError> {
    let enabled = |harness: Harness| adapters.get(harness).map(|a| (harness, a.clone()));

    let Some(text) = harness.filter(|text| !text.is_empty()) else {
        return Ok(adapters
            .harnesses()
            .into_iter()
            .filter_map(enabled)
            .collect());
    };
    let Some(harness) = HARNESSES.into_iter().find(|h| h.as_str() == text) else {
        return Err(OpError::invalid(format!("unknown harness {text:.40}")));
    };

    match enabled(harness) {
        Some(agent) => Ok(vec![agent]),
        None => Err(OpError::rejected(
            ErrorCode::Unsupported,
            format!("harness {text} is not enabled on this server"),
        )),
    }
}

fn chosen_acp_agent(adapters: &Adapters, id: &str) -> Result<Arc<dyn Adapter>, OpError> {
    let id = AcpAgentId::parse(id).map_err(|error| OpError::invalid(error.to_string()))?;

    adapters
        .acp_agent(&id)
        .ok_or_else(|| OpError::not_found("no such ACP agent is configured"))
}

async fn project_folder(app: &App, id: ProjectId) -> Result<PathBuf, OpError> {
    let found = app.store.read(move |conn| live_project(conn, id)).await?;

    Ok(PathBuf::from(found.path))
}

pub async fn get_models(
    State(app): State<Arc<App>>,
    query: Result<Query<ModelsQuery>, QueryRejection>,
) -> Result<Json<ModelsReply>, ApiError> {
    let env = app.environment_id();
    let Query(query) = query.map_err(|error| ApiError::invalid(env, error.body_text()))?;

    if let Some(id) = query.acp_agent.as_deref() {
        let adapter = chosen_acp_agent(&app.submit.adapters, id)
            .map_err(|error| ApiError::from_op(env, error))?;
        let agent = app.models.acp_agent(id, adapter, &app.roots.home).await;

        return Ok(Json(ModelsReply {
            environment_id: env,
            agents: vec![agent],
        }));
    }

    let agents = chosen_agents(&app.submit.adapters, query.harness.as_deref())
        .map_err(|error| ApiError::from_op(env, error))?;
    let agents = match query.project.as_deref() {
        Some(text) => {
            let id = ProjectId(parse_id(env, text)?);
            let folder = project_folder(&app, id)
                .await
                .map_err(|error| ApiError::from_op(env, error))?;

            app.models
                .list_in_project(agents, &app.roots.home, &folder)
                .await
        }
        None => app.models.list(agents, &app.roots.home).await,
    };

    Ok(Json(ModelsReply {
        environment_id: env,
        agents,
    }))
}

/* throttled probe first; replies with stored limits */
pub async fn get_usage_limits(State(app): State<Arc<App>>) -> Result<Json<LimitsReply>, ApiError> {
    let env = app.environment_id();
    let adapters = &app.submit.adapters;

    app.limits_probe
        .refresh(&app.store, adapters, &app.roots.home)
        .await;

    let sources = adapters
        .harnesses()
        .into_iter()
        .filter_map(|harness| Some((harness, adapters.get(harness)?.limits_source())))
        .collect();

    read_limits(&app.store, sources)
        .await
        .map(Json)
        .map_err(|error| ApiError::from_op(env, error))
}

pub async fn get_usage_summary(
    State(app): State<Arc<App>>,
    query: Result<Query<SummaryQuery>, QueryRejection>,
) -> Result<Json<UsageSummaryReply>, ApiError> {
    let env = app.environment_id();
    let Query(query) = query.map_err(|error| ApiError::invalid(env, error.body_text()))?;

    usage_summary(&app.store, query.range)
        .await
        .map(Json)
        .map_err(|error| ApiError::from_op(env, error))
}

pub async fn get_chat_usage(
    State(app): State<Arc<App>>,
    Path(conversation_id): Path<String>,
) -> Result<Json<ChatUsageReply>, ApiError> {
    let env = app.environment_id();
    let conversation_id = ConversationId(parse_id(env, &conversation_id)?);

    chat_usage(&app.store, conversation_id)
        .await
        .map(Json)
        .map_err(|error| ApiError::from_op(env, error))
}
